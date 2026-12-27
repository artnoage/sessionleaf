//! Each practice has a random SQLCipher key. A password unwraps that key.
//! The offline recovery card is a second way to open the very same database.
use crate::books;
use anyhow::{Context, Result, bail, ensure};
use argon2::Argon2;
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, OsRng, rand_core::RngCore},
};
use chrono::Local;
use rusqlite::{Connection, OpenFlags};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, TempDir};
use zeroize::Zeroizing;

type Secret = Zeroizing<[u8; 32]>;
const MAGIC: &[u8; 8] = b"SLEAF001";
const HEADER: usize = 96; // magic, salt, XChaCha nonce, wrapped key including tag

fn derive(password: &str, salt: &[u8]) -> Result<Secret> {
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut *out)
        .map_err(|_| anyhow::anyhow!("Could not process the password."))?;
    Ok(out)
}

fn wrap(key: &Secret, password: &str) -> Result<[u8; HEADER]> {
    ensure!(
        password.chars().count() >= 10,
        "Use at least 10 characters for your password."
    );
    let mut h = [0; HEADER];
    h[..8].copy_from_slice(MAGIC);
    OsRng.fill_bytes(&mut h[8..48]);
    let pass = derive(password, &h[8..24])?;
    let sealed = XChaCha20Poly1305::new((&*pass).into())
        .encrypt(XNonce::from_slice(&h[24..48]), key.as_slice())
        .map_err(|_| anyhow::anyhow!("Could not protect this practice."))?;
    h[48..].copy_from_slice(&sealed);
    Ok(h)
}

fn unwrap(h: &[u8; HEADER], password: &str, recovery: bool) -> Result<Secret> {
    ensure!(&h[..8] == MAGIC, "Unrecognized practice file.");
    let mut key = Zeroizing::new([0u8; 32]);
    if recovery {
        let cleaned = Zeroizing::new(password.trim().replace(['-', ' '], ""));
        hex::decode_to_slice(cleaned.as_bytes(), key.as_mut_slice())
            .context("Check your recovery key.")?;
    } else {
        let pass = derive(password, &h[8..24])?;
        let plain = Zeroizing::new(
            XChaCha20Poly1305::new((&*pass).into())
                .decrypt(XNonce::from_slice(&h[24..48]), &h[48..])
                .map_err(|_| anyhow::anyhow!("Incorrect password or damaged file."))?,
        );
        key.copy_from_slice(&plain);
    }
    Ok(key)
}

pub fn atomic(file: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(file.parent().context("Missing destination.")?)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(file)?;
    Ok(())
}

fn connect(dir: &Path, key: &Secret, create: bool) -> Result<Connection> {
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    }
    let db = Connection::open_with_flags(dir.join("practice.sqlite"), flags)?;
    let raw = Zeroizing::new(format!("x'{}'", hex::encode(**key)));
    db.pragma_update(None, "key", raw.as_str())?;
    let version: String = db
        .query_row("PRAGMA cipher_version", [], |r| r.get(0))
        .context("SQLCipher is required.")?;
    ensure!(!version.is_empty(), "SQLCipher is required.");
    db.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
        r.get::<_, i64>(0)
    })
    .context("Check the recovery key or try another backup.")?;
    db.execute_batch(
        "PRAGMA foreign_keys=ON; PRAGMA temp_store=MEMORY;
        PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; PRAGMA trusted_schema=OFF;",
    )?;
    if create {
        books::initialize(&db)?;
    }
    ensure!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? == 1,
        "Unsupported database version."
    );
    Ok(db)
}

pub struct Vault {
    pub db: Connection,
    dir: PathBuf,
    key: Secret,
    pub demo: bool,
    pub moved: bool,
    pub warning: String,
}
impl Vault {
    pub fn demo() -> Result<Self> {
        let mut v = Self {
            db: Connection::open_in_memory()?,
            dir: PathBuf::new(),
            key: Zeroizing::new([0; 32]),
            demo: true,
            moved: false,
            warning: String::new(),
        };
        v.db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA temp_store=MEMORY;")?;
        books::initialize(&v.db)?;
        books::sample(&mut v.db)?;
        Ok(v)
    }
    pub fn create(root: &Path, password: &str) -> Result<(Self, String)> {
        ensure!(
            !root.join("current").exists(),
            "A practice is already set up."
        );
        let mut key = Zeroizing::new([0; 32]);
        OsRng.fill_bytes(&mut *key);
        let temp = TempDir::new_in(root)?;
        atomic(&temp.path().join("key"), &wrap(&key, password)?)?;
        drop(connect(temp.path(), &key, true)?);
        let recovery = hex::encode(*key);
        Ok((Self::activate(root, temp, key)?, recovery))
    }
    fn activate(root: &Path, temp: TempDir, key: Secret) -> Result<Self> {
        let name = uuid::Uuid::new_v4().to_string();
        let dir = root.join(&name);
        fs::rename(temp.path(), &dir)?;
        let db = connect(&dir, &key, false)?;
        books::snapshot(&db)?;
        atomic(&root.join("current"), name.as_bytes())?;
        Ok(Self {
            db,
            dir,
            key,
            demo: false,
            moved: false,
            warning: String::new(),
        })
    }
    pub fn unlock(root: &Path, password: &str, reset: Option<&str>) -> Result<Self> {
        let name = uuid::Uuid::parse_str(&fs::read_to_string(root.join("current"))?)?;
        let dir = root.join(name.to_string());
        let mut h = [0; HEADER];
        File::open(dir.join("key"))?.read_exact(&mut h)?;
        let key = unwrap(&h, password, reset.is_some())?;
        let db = connect(&dir, &key, false)?;
        if let Some(new) = reset {
            atomic(&dir.join("key"), &wrap(&key, new)?)?;
        }
        let moved = dir.join("moved").exists();
        Ok(Self {
            db,
            dir,
            key,
            demo: false,
            moved,
            warning: String::new(),
        })
    }
    pub fn backup_dir(&self) -> Option<PathBuf> {
        if self.demo {
            return None;
        }
        Some(
            fs::read_to_string(self.dir.join("destination"))
                .map(PathBuf::from)
                .unwrap_or_else(|_| self.dir.join("backups")),
        )
    }
    pub fn destination(&mut self, dir: &Path) -> Result<()> {
        ensure!(!self.demo && dir.is_dir(), "Choose a backup folder.");
        atomic(
            &self.dir.join("destination"),
            dir.to_string_lossy().as_bytes(),
        )?;
        self.daily(true);
        Ok(())
    }
    pub fn last_backup(&self) -> Option<String> {
        if self.demo {
            return None;
        }
        fs::read_to_string(self.dir.join("last")).ok()
    }
    pub fn daily(&mut self, force: bool) {
        if self.demo || self.moved {
            return;
        }
        let now = Local::now();
        let day = now.format("%Y-%m-%d").to_string();
        if !force && self.last_backup().is_some_and(|s| s.starts_with(&day)) {
            return;
        }
        let run = || -> Result<()> {
            let dir = self.backup_dir().context("Missing backup folder")?;
            if !self.dir.join("destination").exists() {
                fs::create_dir_all(&dir)?;
            }
            let prefix = format!(
                "SessionLeaf-{}-",
                &self.dir.file_name().unwrap().to_string_lossy()[..8]
            );
            self.backup(&dir.join(format!("{prefix}{day}.sessionleaf")))?;
            atomic(
                &self.dir.join("last"),
                now.format("%Y-%m-%d %H:%M").to_string().as_bytes(),
            )?;
            // Only rotate snapshots generated for this specific practice on this machine.
            let mut days: Vec<_> = fs::read_dir(&dir)?
                .flatten()
                .filter_map(|f| {
                    let name = f.file_name().into_string().ok()?;
                    let date = chrono::NaiveDate::parse_from_str(
                        name.strip_prefix(&prefix)?.strip_suffix(".sessionleaf")?,
                        "%Y-%m-%d",
                    )
                    .ok()?;
                    Some((date, f.path()))
                })
                .collect();
            days.sort_by_key(|x| x.0);
            let mut weeks = std::collections::HashSet::new();
            for (day, file) in days.into_iter().rev().skip(14) {
                let week = day.format("%G-%V").to_string();
                if !weeks.insert(week) || weeks.len() > 8 {
                    let _ = fs::remove_file(file);
                }
            }
            Ok(())
        };
        self.warning = if run().is_err() {
            "Backup failed. Check your backup folder and available space.".into()
        } else {
            String::new()
        };
    }
    // A single app process owns this DB. Hold the SQLite writer lock throughout
    // the copy and require rollback-journal mode (no unmerged WAL pages).
    pub fn backup(&self, dest: &Path) -> Result<()> {
        ensure!(!self.demo, "Demo data is temporary.");
        ensure!(
            dest.extension().is_some_and(|v| v == "sessionleaf"),
            "Choose a .sessionleaf file."
        );
        let tx = rusqlite::Transaction::new_unchecked(
            &self.db,
            rusqlite::TransactionBehavior::Immediate,
        )?;
        let mode: String = tx.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
        ensure!(mode == "delete", "Unexpected journal mode.");
        let mut file = NamedTempFile::new_in(dest.parent().context("Choose a folder.")?)?;
        let mut mac = backup_mac(&self.key);
        let mut buf = vec![0; 65536];
        for name in ["key", "practice.sqlite"] {
            let mut source = File::open(self.dir.join(name))?;
            loop {
                let n = source.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                mac.update(&buf[..n]);
                file.write_all(&buf[..n])?;
            }
        }
        tx.rollback()?;
        file.write_all(mac.finalize().as_bytes())?;
        file.as_file().sync_all()?;
        verify(file.path(), &self.key, None)?;
        file.persist(dest)?;
        Ok(())
    }
    pub fn restore(root: &Path, path: &Path, password: &str, reset: Option<&str>) -> Result<Self> {
        let temp = TempDir::new_in(root)?;
        let mut header = [0; HEADER];
        File::open(path)?.read_exact(&mut header)?;
        let key = unwrap(&header, password, reset.is_some())?;
        verify(path, &key, Some(temp.path()))?;
        if let Some(p) = reset {
            header = wrap(&key, p)?;
        }
        atomic(&temp.path().join("key"), &header)?;
        let db = connect(temp.path(), &key, false)?;
        let status: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        ensure!(
            status == "ok",
            "The restored database failed its integrity check."
        );
        ensure!(
            !db.prepare("PRAGMA foreign_key_check")?.exists([])?,
            "Incomplete practice records."
        );
        drop(db);
        Self::activate(root, temp, key)
    }
    pub fn moved(&mut self, value: bool) -> Result<()> {
        ensure!(!self.demo, "Demo data is temporary.");
        if value {
            atomic(&self.dir.join("moved"), b"read-only")?;
        } else if self.moved {
            fs::remove_file(self.dir.join("moved"))?;
        }
        self.moved = value;
        Ok(())
    }
}

fn backup_mac(key: &Secret) -> blake3::Hasher {
    blake3::Hasher::new_keyed(&blake3::derive_key(
        "SessionLeaf v1 encrypted backup authentication",
        key.as_slice(),
    ))
}

fn verify(path: &Path, key: &Secret, extract: Option<&Path>) -> Result<()> {
    let mut file = File::open(path)?;
    let mut mac = backup_mac(key);
    let len = file.metadata()?.len();
    ensure!(len > (HEADER + 32) as u64, "Backup is incomplete.");
    let mut out = extract
        .map(|dir| File::create(dir.join("practice.sqlite")))
        .transpose()?;
    let mut buf = vec![0; 65536];
    file.read_exact(&mut buf[..HEADER])?;
    mac.update(&buf[..HEADER]);
    let mut stream = Read::by_ref(&mut file).take(len - HEADER as u64 - 32);
    loop {
        let n = stream.read(&mut buf)?;
        if n == 0 {
            break;
        }
        mac.update(&buf[..n]);
        if let Some(f) = &mut out {
            f.write_all(&buf[..n])?;
        }
    }
    let mut tag = [0; 32];
    file.read_exact(&mut tag)?;
    if mac.finalize() != blake3::Hash::from_bytes(tag) {
        bail!("Incorrect recovery key or damaged backup. Original practice unchanged.");
    }
    if let Some(f) = out {
        f.sync_all()?;
    }
    Ok(())
}
