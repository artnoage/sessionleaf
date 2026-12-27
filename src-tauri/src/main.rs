#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod books;
mod files;
mod invoice;
#[cfg(test)]
mod tests;
mod vault;

use anyhow::{Context, Result, ensure};
use books::{field, snapshot};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Manager, State};
use vault::Vault;

struct Desktop {
    root: PathBuf,
    _lock: File,
    practice: Option<Vault>,
}
type Shared = Arc<Mutex<Desktop>>;

impl Desktop {
    fn new(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(&root)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        }
        let lock = File::create(root.join("session.lock"))?;
        fs2::FileExt::try_lock_exclusive(&lock).context("SessionLeaf is already running.")?;
        Ok(Self {
            root,
            _lock: lock,
            practice: None,
        })
    }
    fn close(&mut self) {
        if let Some(mut v) = self.practice.take() {
            v.daily(true);
        }
    }
    fn run(&mut self, cmd: &Value) -> Result<Value> {
        let action = field(cmd, "kind")?;
        let exists = self.root.join("current").is_file();
        let password = cmd["password"].as_str().unwrap_or("");
        let reset = cmd["reset"].as_str();
        let mut recovery = String::new();
        let mut result = String::new();
        match action {
            "start" => return Ok(json!({"exists":exists})),
            "lock" => {
                self.close();
                return Ok(json!({"exists":exists}));
            }
            "demo" => {
                self.close();
                self.practice = Some(Vault::demo()?);
            }
            "create" => {
                let (v, key) = Vault::create(&self.root, password)?;
                self.practice = Some(v);
                recovery = key;
            }
            "unlock" => self.practice = Some(Vault::unlock(&self.root, password, reset)?),
            "restore" => {
                ensure!(
                    !exists || self.practice.as_ref().is_some_and(|v| !v.demo),
                    "Unlock your current practice before restoring."
                );
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("SessionLeaf", &["sessionleaf"])
                    .pick_file()
                else {
                    return Ok(Value::Null);
                };
                let v = Vault::restore(&self.root, &path, password, reset)?;
                self.close();
                self.practice = Some(v);
            }
            _ => {
                let v = self
                    .practice
                    .as_mut()
                    .context("Unlock your practice first.")?;
                match action {
                    "get" => {}
                    "preview" => {
                        let b = snapshot(&v.db)?;
                        let bill = b.bill(
                            &serde_json::from_value::<Vec<String>>(cmd["ids"].clone())?,
                            field(cmd, "language")?,
                        )?;
                        return Ok(serde_json::to_value(bill)?);
                    }
                    "pdf" => return files::pdf(&v.db, cmd),
                    "export" => return files::export(&snapshot(&v.db)?, cmd),
                    "receipt" => return files::receipt(&v.db, field(cmd, "id")?),
                    "resume" => v.moved(false)?,
                    "backup" | "move" => {
                        ensure!(!v.demo && !v.moved, "Choose the active practice.");
                        let Some(dest) = files::save(
                            &format!("SessionLeaf-{}.sessionleaf", books::today()),
                            "sessionleaf",
                        )?
                        else {
                            return Ok(Value::Null);
                        };
                        v.backup(&dest)?;
                        if action == "move" {
                            v.moved(true)?;
                        }
                    }
                    _ => {
                        ensure!(!v.moved, "This copy is read-only after transfer.");
                        match action {
                            "folder" => {
                                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                    v.destination(&dir)?;
                                }
                            }
                            "readClients" => return files::read_clients(),
                            "draft" => {
                                // Ignore delayed autosaves that arrive after the edit committed.
                                v.db.execute(
                                    "UPDATE settings SET drafts=?1 WHERE id=1 AND ?2 =
                                        (SELECT coalesce(max(rev),0) FROM operations)",
                                    rusqlite::params![
                                        books::body(&cmd["data"])?,
                                        cmd["rev"].as_i64()
                                    ],
                                )?;
                                return Ok(Value::Null);
                            }
                            "attach" => {
                                files::attach(&mut v.db, field(cmd, "id")?)?;
                                v.daily(false);
                            }
                            _ => {
                                result = books::apply(&mut v.db, cmd)?;
                                v.daily(action == "issue" || action == "cancel");
                            }
                        }
                    }
                }
            }
        }
        let v = self.practice.as_ref().context("Practice unavailable.")?;
        Ok(
            json!({"book":snapshot(&v.db)?,"demo":v.demo,"moved":v.moved,"backup":v.last_backup(),
            "folder":v.backup_dir(),"warning":v.warning,"result":result,"recovery":recovery}),
        )
    }
}

#[tauri::command]
async fn dispatch(state: State<'_, Shared>, cmd: Value) -> Result<Value, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut desktop = state
            .lock()
            .map_err(|_| "Please restart SessionLeaf.".to_string())?;
        desktop.run(&cmd).map_err(|e| e.to_string())
    })
    .await
    .map_err(|_| "Command interrupted.".to_string())?
}
fn main() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let root = app.path().app_local_data_dir()?;
            match Desktop::new(root) {
                Ok(d) => {
                    app.manage(Arc::new(Mutex::new(d)));
                }
                Err(e) => {
                    rfd::MessageDialog::new()
                        .set_title("SessionLeaf")
                        .set_description(e.to_string())
                        .show();
                    std::process::exit(1)
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .expect("SessionLeaf failed to start");
    app.run(|handle, event| {
        if matches!(event, tauri::RunEvent::Exit)
            && let Ok(mut d) = handle.state::<Shared>().lock()
        {
            d.close();
        }
    });
}
