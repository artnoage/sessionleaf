use crate::invoice;
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, Days, Local, NaiveDate};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub fn id() -> String {
    Uuid::new_v4().to_string()
}
pub fn today() -> String {
    Local::now().date_naive().to_string()
}
pub fn date(s: &str) -> Result<NaiveDate> {
    let d = NaiveDate::parse_from_str(s, "%Y-%m-%d").context("Choose a valid date.")?;
    ensure!(
        d.to_string() == s && (1900..=2200).contains(&d.year()),
        "Check the date."
    );
    Ok(d)
}
pub fn body<T: Serialize>(v: &T) -> Result<String> {
    Ok(serde_json::to_string(v)?)
}

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Service {
    pub name: String,
    pub minutes: i64,
    pub fee: i64,
    pub location: String,
    pub net: bool,
    pub exempt: bool,
    pub effective: String,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Practice {
    pub name: String,
    pub address: String,
    pub email: String,
    pub iban: String,
    pub tax_id: String,
    pub prefix: String,
    pub next: i64,
    pub days: i64,
    pub language: String,
    pub footer: String,
    pub tax: String,
    pub change: String,
    pub next_tax: String,
    pub vat: i64,
    pub started: String,
    pub cutoff: String,
    pub opening: i64,
    pub previous: i64,
    pub prior_limit: i64,
    pub current_limit: i64,
    pub first_limit: i64,
    pub warning: i64,
    pub rule_year: i32,
    pub rule_note: String,
    pub services: Vec<Service>,
    pub goal: i64,
}
impl Default for Practice {
    fn default() -> Self {
        Self {
            name: String::new(),
            address: String::new(),
            email: String::new(),
            iban: String::new(),
            tax_id: String::new(),
            prefix: "SL-".into(),
            next: 1,
            days: 14,
            language: "de".into(),
            footer: String::new(),
            tax: String::new(),
            change: String::new(),
            next_tax: "vat".into(),
            vat: 1900,
            started: String::new(),
            cutoff: String::new(),
            opening: 0,
            previous: 0,
            prior_limit: 2500000,
            current_limit: 10000000,
            first_limit: 2500000,
            warning: 90,
            rule_year: Local::now().year(),
            rule_note: "Germany · §19 UStG".into(),
            services: vec![],
            goal: 0,
        }
    }
}
impl Practice {
    pub fn status(&self, day: &str) -> &str {
        if !self.change.is_empty() && day >= self.change.as_str() {
            &self.next_tax
        } else {
            &self.tax
        }
    }
    fn validate(&self) -> Result<()> {
        for d in [&self.cutoff, &self.change, &self.started] {
            if !d.is_empty() {
                date(d)?;
            }
        }
        ensure!(
            matches!(self.tax.as_str(), "" | "small" | "vat")
                && matches!(self.next_tax.as_str(), "small" | "vat"),
            "Check your VAT status."
        );
        ensure!(
            (0..=10000).contains(&self.vat)
                && self.vat > 0
                && self.prior_limit > 0
                && self.first_limit > 0
                && self.current_limit > 0
                && (1..=100).contains(&self.warning),
            "Check VAT rates and limits."
        );
        ensure!(
            (1..=999999999).contains(&self.next) && (0..=365).contains(&self.days),
            "Check invoice numbering and payment terms."
        );
        ensure!(
            self.prefix.len() <= 24
                && self
                    .prefix
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)),
            "Use a short invoice prefix."
        );
        ensure!(
            (2000..=2200).contains(&self.rule_year)
                && (self.cutoff.is_empty() || self.cutoff.starts_with(&self.rule_year.to_string()))
                && self.opening >= 0
                && self.previous >= 0
                && self.goal >= 0
                && (self.opening == 0 || self.cutoff.starts_with(&self.rule_year.to_string())),
            "Opening receipts need a cutoff date in the selected year."
        );
        ensure!(
            matches!(self.language.as_str(), "de" | "en" | "el"),
            "Choose an invoice language."
        );
        for s in &self.services {
            check_service(s)?;
        }
        Ok(())
    }
}
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Client {
    pub id: String,
    pub name: String,
    pub recipient: String,
    pub address: String,
    pub email: String,
    pub phone: String,
    pub status: String,
    pub source: String,
    pub frequency: String,
    pub billing: String,
    pub method: String,
    pub rates: Vec<Service>,
    pub domestic: bool,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Visit {
    pub id: String,
    pub client: String,
    pub date: String,
    pub service: String,
    pub location: String,
    pub minutes: i64,
    pub kind: String,
    pub gross: i64,
    pub vat: i64,
    pub rate: i64,
    pub tax: String,
    pub source: String,
    pub initial: i64,
    pub net: bool,
    #[serde(default)]
    pub void: bool,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Payment {
    pub id: String,
    pub client: String,
    pub date: String,
    pub amount: i64,
    pub method: String,
    pub reversed: String,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Allocation {
    pub payment: String,
    pub visit: String,
    pub date: String,
    pub amount: i64,
}
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Expense {
    pub id: String,
    pub date: String,
    pub title: String,
    pub amount: i64,
    pub category: String,
    pub paid: bool,
    pub repeat: bool,
    pub attachment: bool,
    pub series: String,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bill {
    pub id: String,
    pub client: String,
    pub number: String,
    pub issued: String,
    pub due: String,
    pub language: String,
    pub issuer: String,
    pub from_address: String,
    pub recipient: String,
    pub address: String,
    pub tax_id: String,
    pub iban: String,
    pub email: String,
    pub footer: String,
    pub lines: Vec<Visit>,
    pub gross: i64,
    pub vat: i64,
    pub paid: i64,
    pub cancelled: String,
    pub correction: String,
    #[serde(default)]
    pub review_tax: bool,
    #[serde(default)]
    pub rule_reference: String,
}
#[derive(Serialize, Deserialize, Debug)]
pub struct Book {
    pub rev: i64,
    pub practice: Practice,
    pub clients: Vec<Client>,
    pub visits: Vec<Visit>,
    pub payments: Vec<Payment>,
    pub allocations: Vec<Allocation>,
    pub invoices: Vec<Bill>,
    pub expenses: Vec<Expense>,
    pub drafts: Value,
    pub balances: HashMap<String, i64>,
    pub credits: HashMap<String, i64>,
    pub tax_info: Value,
}
pub fn initialize(db: &Connection) -> Result<()> {
    db.execute_batch(include_str!("schema.sql"))?;
    db.execute(
        "INSERT INTO settings VALUES(1,?1,'{}')",
        [body(&Practice::default())?],
    )?;
    Ok(())
}
fn values<T: DeserializeOwned>(db: &Connection, sql: &str) -> Result<Vec<T>> {
    let mut statement = db.prepare(sql)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|s| Ok(serde_json::from_str(&s?)?)).collect()
}
pub fn snapshot(db: &Connection) -> Result<Book> {
    let (p, d): (String, String) =
        db.query_row("SELECT body,drafts FROM settings WHERE id=1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let mut b = Book {
        rev: db.query_row("SELECT coalesce(max(rev),0) FROM operations", [], |r| {
            r.get(0)
        })?,
        practice: serde_json::from_str(&p)?,
        drafts: serde_json::from_str(&d)?,
        clients: values(db, "SELECT body FROM clients ORDER BY rowid")?,
        visits: values(db, "SELECT body FROM visits ORDER BY rowid")?,
        payments: values(db, "SELECT body FROM payments ORDER BY rowid")?,
        allocations: values(db, "SELECT body FROM allocations ORDER BY rowid")?,
        invoices: values(db, "SELECT body FROM invoices ORDER BY rowid")?,
        expenses: values(db, "SELECT body FROM expenses ORDER BY rowid")?,
        balances: HashMap::new(),
        credits: HashMap::new(),
        tax_info: Value::Null,
    };
    let active: HashSet<_> = b
        .payments
        .iter()
        .filter(|p| p.reversed.is_empty())
        .map(|p| p.id.clone())
        .collect();
    for v in &b.visits {
        b.balances
            .insert(v.id.clone(), if v.void { 0 } else { v.gross });
    }
    for p in &b.payments {
        if active.contains(&p.id) {
            *b.credits.entry(p.client.clone()).or_default() += p.amount;
        }
    }
    let clients: HashMap<_, _> = b.payments.iter().map(|p| (&p.id, &p.client)).collect();
    for a in b.allocations.iter().filter(|a| active.contains(&a.payment)) {
        *b.balances.get_mut(&a.visit).context("Visit missing")? -= a.amount;
        *b.credits
            .get_mut(clients[&a.payment])
            .context("Credit missing")? -= a.amount;
    }
    b.tax_info = b.thresholds(b.practice.rule_year);
    Ok(b)
}
impl Book {
    fn client(&self, id: &str) -> Result<&Client> {
        self.clients
            .iter()
            .find(|c| c.id == id)
            .context("Select a client.")
    }
    fn visit(&self, id: &str) -> Result<&Visit> {
        self.visits
            .iter()
            .find(|v| v.id == id && !v.void)
            .context("Session is no longer available.")
    }
    pub fn billed(&self, id: &str) -> bool {
        self.invoices
            .iter()
            .any(|b| b.cancelled.is_empty() && b.lines.iter().any(|l| l.id == id))
    }
    fn allocated(&self, p: &Payment) -> i64 {
        self.allocations
            .iter()
            .filter(|a| a.payment == p.id)
            .map(|a| a.amount)
            .sum()
    }
    fn qualifying(&self, year: i32) -> i64 {
        let p = &self.practice;
        let mut amount = if p.rule_year == year { p.opening } else { 0 };
        let exempt: HashSet<_> = self
            .visits
            .iter()
            .filter(|v| v.tax == "exempt")
            .map(|v| &v.id)
            .collect();
        for r in &self.payments {
            let eligible = r.amount
                - self
                    .allocations
                    .iter()
                    .filter(|a| a.payment == r.id && exempt.contains(&a.visit))
                    .map(|a| a.amount)
                    .sum::<i64>();
            let in_period = |s: &str| {
                s.starts_with(&year.to_string()) && (p.rule_year != year || s > p.cutoff.as_str())
            };
            if in_period(&r.date) {
                amount += eligible;
            }
            if in_period(&r.reversed) {
                amount -= eligible;
            }
        }
        amount
    }
    fn thresholds(&self, year: i32) -> Value {
        let p = &self.practice;
        let received = self.qualifying(year);
        let prior = if year == p.rule_year {
            p.previous.max(self.qualifying(year - 1))
        } else {
            self.qualifying(year - 1)
        };
        let limit = if p.started.starts_with(&year.to_string()) {
            p.first_limit
        } else {
            p.current_limit
        };
        json!({"received":received,"prior":prior,"limit":limit,"crossed":received>limit,"priorCrossed":prior>p.prior_limit,
            "nextYear":received>p.prior_limit,"warning":received*100>=limit*p.warning})
    }
    pub fn bill(&self, ids: &[String], language: &str) -> Result<Bill> {
        let p = &self.practice;
        let now = today();
        ensure!(!ids.is_empty(), "Choose at least one session.");
        ensure!(
            matches!(language, "de" | "en" | "el"),
            "Choose an invoice language."
        );
        ensure!(
            !p.name.trim().is_empty()
                && !p.address.trim().is_empty()
                && !p.tax_id.trim().is_empty()
                && !p.tax.is_empty(),
            "Complete your invoice settings first."
        );
        let mut seen = HashSet::new();
        let mut lines = vec![];
        let c = self.client(&self.visit(&ids[0])?.client)?;
        ensure!(
            c.domestic,
            "Only German private recipients are supported here. Review platform, business or foreign invoices separately."
        );
        ensure!(
            !c.address.trim().is_empty(),
            "Add the billing address to this client first."
        );
        let mut paid = 0;
        let mut review_tax = false;
        for id in ids {
            let v = self.visit(id)?;
            ensure!(
                v.client == c.id && v.gross > 0 && seen.insert(id) && !self.billed(id),
                "Select unpaid or paid sessions for one client that have not been invoiced."
            );
            let mut line = v.clone();
            let status = p.status(&v.date);
            if line.tax != "exempt" && line.tax != status {
                // A fee may have been recorded before the practice was configured.
                // Only reconcile the tax split when the total charge stays unchanged.
                ensure!(
                    !line.net,
                    "This net price needs a fee review. Edit the session before issuing."
                );
                line.tax = status.into();
                line.rate = if status == "vat" { p.vat } else { 0 };
                line.vat = tax_amount(line.gross, line.rate, false);
                review_tax = true;
            }
            if line.tax == "small" {
                ensure!(
                    !p.started.is_empty(),
                    "Enter your business start date in the VAT settings."
                );
                let flags = self.thresholds(date(&line.date)?.year());
                let before_change = p.next_tax == "vat" && line.date < p.change && p.change <= now;
                ensure!(
                    flags["priorCrossed"] != true && (flags["crossed"] != true || before_change),
                    "Review the small-business turnover limits before issuing this invoice."
                );
                review_tax |= flags["crossed"] == true;
            }
            paid += v.gross - self.balances[id];
            lines.push(line);
        }
        lines.sort_by_key(|v| v.date.clone());
        let number = format!("{}{:04}", p.prefix, p.next);
        ensure!(
            !self
                .invoices
                .iter()
                .any(|b| b.number == number || b.correction == number),
            "Invoice number already used. Update your numbering."
        );
        Ok(Bill {
            id: String::new(),
            client: c.id.clone(),
            number,
            issued: now.clone(),
            due: (date(&now)? + Days::new(p.days as u64)).to_string(),
            language: language.into(),
            issuer: p.name.clone(),
            from_address: p.address.clone(),
            tax_id: p.tax_id.clone(),
            iban: p.iban.clone(),
            email: p.email.clone(),
            recipient: if c.recipient.trim().is_empty() {
                c.name.clone()
            } else {
                c.recipient.clone()
            },
            address: c.address.clone(),
            footer: p.footer.clone(),
            gross: lines.iter().map(|v| v.gross).sum(),
            vat: lines.iter().map(|v| v.vat).sum(),
            lines,
            paid,
            cancelled: String::new(),
            correction: String::new(),
            review_tax,
            rule_reference: p.rule_note.clone(),
        })
    }
}

fn money(amount: i64) -> Result<()> {
    ensure!(
        (1..=100_000_000).contains(&amount),
        "Enter an amount between €0.01 and €1,000,000."
    );
    Ok(())
}
fn check_service(s: &Service) -> Result<()> {
    ensure!(
        !s.name.trim().is_empty() && (1..=1440).contains(&s.minutes),
        "Enter a service and a duration between 1 and 1440 minutes."
    );
    if !s.effective.is_empty() {
        date(&s.effective)?;
    }
    money(s.fee)
}
fn tax_amount(fee: i64, rate: i64, net: bool) -> i64 {
    let divisor = if net { 10000 } else { 10000 + rate };
    (fee * rate + divisor / 2) / divisor
}
fn visit_record(p: &Practice, c: &Client, day: &str, s: &Service, kind: &str) -> Result<Visit> {
    date(day)?;
    ensure!(day <= today().as_str(), "Choose today or an earlier date.");
    ensure!(
        matches!(kind, "completed" | "cancelled" | "late" | "no-show"),
        "Choose a session status."
    );
    let free = kind == "cancelled" || (kind == "no-show" && s.fee == 0);
    if !free {
        check_service(s)?;
    }
    let tax = if s.exempt { "exempt" } else { p.status(day) };
    let rate = if tax == "vat" { p.vat } else { 0 };
    let fee = if free { 0 } else { s.fee };
    let vat = tax_amount(fee, rate, s.net);
    Ok(Visit {
        id: id(),
        client: c.id.clone(),
        date: day.into(),
        service: s.name.clone(),
        location: s.location.clone(),
        minutes: s.minutes,
        kind: kind.into(),
        gross: fee + if s.net { vat } else { 0 },
        vat,
        rate,
        tax: tax.into(),
        initial: fee,
        net: s.net,
        source: c.source.clone(),
        void: false,
    })
}

fn save_settings(db: &Connection, p: &Practice) -> Result<()> {
    p.validate()?;
    db.execute("UPDATE settings SET body=?1 WHERE id=1", [body(p)?])?;
    Ok(())
}
fn save_client(db: &Connection, mut c: Client) -> Result<String> {
    ensure!(!c.name.trim().is_empty(), "Enter the client’s name.");
    for r in &c.rates {
        check_service(r)?;
    }
    if c.id.is_empty() {
        c.id = id();
    }
    db.execute(
        "INSERT INTO clients VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET body=excluded.body",
        params![c.id, body(&c)?],
    )?;
    Ok(c.id)
}
fn save_session(db: &Connection, v: &Visit) -> Result<()> {
    db.execute(
        "INSERT INTO visits VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET body=excluded.body",
        params![v.id, v.client, body(v)?],
    )?;
    Ok(())
}
fn receipt(db: &Connection, b: &Book, cmd: &Value) -> Result<String> {
    let client = field(cmd, "client")?;
    b.client(client)?;
    let method = field(cmd, "method")?;
    let amount = cmd["amount"].as_i64().unwrap_or(0);
    money(amount)?;
    let day = field(cmd, "date")?;
    ensure!(
        date(day)? <= Local::now().date_naive(),
        "The payment date cannot be in the future."
    );
    let ids: Vec<String> = serde_json::from_value(cmd["ids"].clone())?;
    let mut remaining = amount;
    let mut sources = vec![];
    if method == "credit" {
        for p in b
            .payments
            .iter()
            .filter(|p| p.client == client && p.reversed.is_empty() && p.date.as_str() <= day)
        {
            let available = p.amount - b.allocated(p);
            if available > 0 {
                sources.push((p.id.clone(), available));
            }
        }
        ensure!(
            sources.iter().map(|(_, n)| n).sum::<i64>() >= amount,
            "Insufficient credit on this date."
        );
    } else {
        let p = Payment {
            id: id(),
            client: client.into(),
            date: day.into(),
            amount,
            method: method.into(),
            reversed: String::new(),
        };
        db.execute(
            "INSERT INTO payments VALUES(?1,?2,?3)",
            params![p.id, p.client, body(&p)?],
        )?;
        sources.push((p.id, amount));
    }
    let mut seen = HashSet::new();
    for visit in ids {
        let v = b.visit(&visit)?;
        ensure!(
            seen.insert(visit.clone()) && v.client == client && b.balances[&visit] > 0,
            "Check the selected sessions."
        );
        let mut due = b.balances[&visit];
        for (payment, available) in &mut sources {
            let n = due.min(*available).min(remaining);
            if n > 0 {
                let a = Allocation {
                    payment: payment.clone(),
                    visit: visit.clone(),
                    date: day.to_owned(),
                    amount: n,
                };
                db.execute(
                    "INSERT INTO allocations VALUES(?1,?2,?3)",
                    params![payment.as_str(), visit, body(&a)?],
                )?;
                due -= n;
                *available -= n;
                remaining -= n;
            }
        }
    }
    ensure!(
        remaining == 0 || (method != "credit" && cmd["advance"] == true),
        "Confirm the extra amount as client credit."
    );
    Ok(sources[0].0.clone())
}
pub fn field<'a>(cmd: &'a Value, name: &str) -> Result<&'a str> {
    cmd[name]
        .as_str()
        .with_context(|| format!("Missing field {name}."))
}
fn input<T: DeserializeOwned>(v: &Value) -> Result<T> {
    Ok(serde_json::from_value(v.clone())?)
}
pub fn apply(db: &mut Connection, cmd: &Value) -> Result<String> {
    let tx = db.transaction()?;
    let action = field(cmd, "kind")?;
    let token = field(cmd, "token")?;
    if let Some(result) = tx
        .query_row(
            "SELECT result FROM operations WHERE token=?1",
            [token],
            |r| r.get(0),
        )
        .optional()?
    {
        return Ok(result);
    }
    let b = snapshot(&tx)?;
    ensure!(
        cmd["rev"] == b.rev,
        "Records changed. Reopen this view to refresh it."
    );
    let mut result = String::new();
    match action {
        "settings" => {
            let p: Practice = input(&cmd["data"])?;
            if p.prefix == b.practice.prefix && !b.invoices.is_empty() {
                ensure!(p.next >= b.practice.next, "Choose a new invoice number.");
            }
            save_settings(&tx, &p)?;
        }
        "client" => result = save_client(&tx, input(&cmd["data"])?)?,
        "import" => {
            let mut names: HashSet<_> = b
                .clients
                .iter()
                .map(|c| c.name.trim().to_lowercase())
                .collect();
            for mut c in input::<Vec<Client>>(&cmd["data"])? {
                c.id.clear();
                ensure!(
                    names.insert(c.name.trim().to_lowercase()),
                    "Duplicate name in import. Review the selected rows."
                );
                save_client(&tx, c)?;
            }
        }
        "session" | "void" => {
            let old = cmd["id"]
                .as_str()
                .filter(|id| !id.is_empty())
                .map(|id| b.visit(id))
                .transpose()?;
            if let Some(v) = old {
                ensure!(
                    !b.billed(&v.id) && b.balances[&v.id] == v.gross,
                    "Reverse the payment or cancel the invoice before changing this session."
                );
            }
            let v = if action == "void" {
                let mut v = old.context("Choose a session.")?.clone();
                v.void = true;
                v
            } else {
                let c = b.client(field(cmd, "client")?)?;
                let day = field(cmd, "date")?;
                let status = field(cmd, "status")?;
                let mut service: Service = input(&cmd["service"])?;
                if status == "no-show" && cmd["chargeNoShow"] != true {
                    service.fee = 0;
                }
                let mut v = visit_record(&b.practice, c, day, &service, status)?;
                if old.is_none()
                    && status == "completed"
                    && c.rates.is_empty()
                    && cmd["rememberRate"] == true
                {
                    let mut updated = c.clone();
                    service.effective = day.into();
                    updated.rates.push(service);
                    save_client(&tx, updated)?;
                }
                if let Some(old) = old {
                    ensure!(old.client == v.client, "Choose the same client.");
                    v.id = old.id.clone();
                }
                v
            };
            result = v.id.clone();
            save_session(&tx, &v)?;
        }
        "payment" => result = receipt(&tx, &b, cmd)?,
        "reverse" => {
            let id = field(cmd, "id")?;
            let mut p = b
                .payments
                .iter()
                .find(|p| p.id == id && p.reversed.is_empty())
                .context("Payment already reversed.")?
                .clone();
            p.reversed = today();
            tx.execute(
                "UPDATE payments SET body=?1 WHERE id=?2",
                params![body(&p)?, id],
            )?;
        }
        "issue" => {
            let mut bill = b.bill(&input::<Vec<String>>(&cmd["ids"])?, field(cmd, "language")?)?;
            ensure!(
                cmd["preview"] == serde_json::to_value(&bill)?,
                "Invoice has changed. Preview it again."
            );
            ensure!(
                !bill.review_tax || cmd["confirmed"] == true,
                "Check the VAT treatment of these sessions before issuing."
            );
            bill.id = id();
            let pdf = invoice::render(&bill, false)?;
            result = bill.id.clone();
            tx.execute(
                "INSERT INTO invoices(id, number, body, pdf) VALUES (?1,?2,?3,?4)",
                params![bill.id, bill.number, body(&bill)?, pdf],
            )?;
            for v in &bill.lines {
                if b.visit(&v.id)?.tax != v.tax {
                    save_session(&tx, v)?;
                }
                tx.execute("INSERT INTO billed VALUES (?1,?2)", params![v.id, bill.id])?;
            }
            let mut p = b.practice;
            p.next += 1;
            save_settings(&tx, &p)?;
        }
        "cancel" => {
            let id = field(cmd, "id")?;
            let mut bill = b
                .invoices
                .iter()
                .find(|b| b.id == id && b.cancelled.is_empty())
                .context("Invoice already cancelled.")?
                .clone();
            bill.cancelled = today();
            let mut p = b.practice;
            bill.correction = format!("{}{:04}", p.prefix, p.next);
            ensure!(
                !b.invoices
                    .iter()
                    .any(|b| b.number == bill.correction || b.correction == bill.correction),
                "Update your invoice numbering."
            );
            let pdf = invoice::render(&bill, true)?;
            tx.execute(
                "UPDATE invoices SET body=?1,cancellation=?2 WHERE id=?3",
                params![body(&bill)?, pdf, id],
            )?;
            tx.execute("DELETE FROM billed WHERE invoice=?1", [id])?;
            p.next += 1;
            save_settings(&tx, &p)?;
        }
        "expense" => {
            let mut e: Expense = input(&cmd["data"])?;
            money(e.amount)?;
            date(&e.date)?;
            ensure!(!e.title.trim().is_empty(), "Enter a description.");
            if e.id.is_empty() {
                e.id = id();
                e.attachment = false;
            }
            if !e.series.is_empty() {
                ensure!(
                    !b.expenses.iter().any(|x| x.id != e.id
                        && (x.series == e.series || x.id == e.series)
                        && x.date[..7] == e.date[..7]),
                    "This expense was already recorded this month."
                );
            }
            result = e.id.clone();
            tx.execute("INSERT INTO expenses(id,body) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET body=excluded.body",params![e.id,body(&e)?])?;
        }
        _ => bail!("Unknown action."),
    }
    if cmd["clearDraft"] == true {
        tx.execute("UPDATE settings SET drafts='{}' WHERE id=1", [])?;
    }
    tx.execute(
        "INSERT INTO operations(token,action,result) VALUES (?1,?2,?3)",
        params![token, action, result],
    )?;
    tx.commit()?;
    Ok(result)
}

pub fn sample(db: &mut Connection) -> Result<()> {
    let now = Local::now().date_naive();
    let service = |name: &str, fee, minutes| Service {
        name: name.into(),
        fee,
        minutes,
        location: "Studio".into(),
        ..Default::default()
    };
    let services = vec![
        service("Individual", 7000, 50),
        service("Couples", 11000, 90),
        service("Online", 6000, 50),
    ];
    let p = Practice {
        name: "Willow Practice".into(),
        address: "Beispielstraße 12\n10115 Berlin".into(),
        tax_id: "DEMO".into(),
        email: "hello@example.invalid".into(),
        started: "2019-01-01".into(),
        tax: "small".into(),
        next: 42,
        services: services.clone(),
        ..Default::default()
    };
    save_settings(db, &p)?;
    let mut visits = vec![];
    for (i, (name, n)) in [
        ("Lea Berger", 0),
        ("Jonas Schulz", 2),
        ("Anika Hahn", 0),
        ("Sofia Lind", 1),
        ("Emil Brandt", 0),
        ("Dina Weber", 2),
        ("Ben König", 0),
    ]
    .iter()
    .enumerate()
    {
        let mut s = services[*n].clone();
        if *n == 2 {
            s.location = "Online".into();
        }
        let client = Client {
            name: name.to_string(),
            address: format!("Musterweg {}\n10115 Berlin", i + 1),
            status: "Active".into(),
            source: "Private".into(),
            method: "Transfer".into(),
            rates: vec![s.clone()],
            domestic: true,
            ..Default::default()
        };
        let cid = save_client(db, client.clone())?;
        let mut c = client;
        c.id = cid.clone();
        let d = (now - Days::new(if i < 4 { 0 } else { (i - 3) as u64 })).to_string();
        let v = visit_record(&p, &c, &d, &s, "completed")?;
        save_session(db, &v)?;
        if i == 0 || i == 2 || i == 4 || i == 6 {
            let b = snapshot(db)?;
            receipt(
                db,
                &b,
                &json!({"client":cid,"method":"Transfer","date":d,"ids":[v.id],"amount":if i==2{3000}else{v.gross}}),
            )?;
        }
        visits.push(v.id);
    }
    let bill = snapshot(db)?.bill(&visits[0..1], "en")?;
    apply(
        db,
        &json!({"kind":"issue","ids":[visits[0]],"language":"en","preview":bill,"rev":0,"token":id()}),
    )?;
    apply(
        db,
        &json!({"kind":"expense","data":{"title":"Studio rent","amount":45000,"category":"Business","date":now.with_day(1).unwrap().to_string(),"paid":true,"repeat":true},"rev":1,"token":id()}),
    )?;
    Ok(())
}
