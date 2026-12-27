use crate::{books::*, vault::atomic};
use anyhow::{Context, Result, bail, ensure};
use calamine::{Reader, open_workbook_auto};
use rfd::FileDialog;
use rusqlite::{Connection, params};
use rust_xlsxwriter::{Format, Workbook};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub fn save(name: &str, ext: &str) -> Result<Option<PathBuf>> {
    let pick = FileDialog::new()
        .set_file_name(name)
        .add_filter(ext, [ext].as_slice())
        .save_file();
    if let Some(ref path) = pick {
        ensure!(
            path.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case(ext)),
            "Choose a file ending in .{ext}"
        );
    }
    Ok(pick)
}
pub fn pdf(db: &Connection, cmd: &Value) -> Result<Value> {
    let id = field(cmd, "id")?;
    let cancel = cmd["cancel"] == true;
    let (b, pdf): (String, Vec<u8>) = db.query_row(
        if cancel {
            "SELECT body,cancellation FROM invoices WHERE id=?1"
        } else {
            "SELECT body,pdf FROM invoices WHERE id=?1"
        },
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let bill: Bill = serde_json::from_str(&b)?;
    let number = if cancel { bill.correction } else { bill.number };
    let name = format!("{}.pdf", number.replace('/', "-"));
    let Some(path) = save(&name, "pdf")? else {
        return Ok(Value::Null);
    };
    atomic(&path, &pdf)?;
    if cmd["open"] == true {
        open::that(&path).context("PDF saved. Open it in your PDF viewer to print.")?;
    }
    Ok(json!(true))
}
pub fn read_clients() -> Result<Value> {
    let Some(path) = FileDialog::new()
        .add_filter("Spreadsheet", &["csv", "xlsx"])
        .pick_file()
    else {
        return Ok(Value::Null);
    };
    ensure!(
        path.metadata()?.len() < 10_000_000,
        "Choose a file smaller than 10 MB."
    );
    let rows: Vec<Vec<String>> = if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("csv"))
    {
        let content = std::fs::read_to_string(path)?;
        let first = content.lines().next().unwrap_or("");
        let delim = if first.matches(';').count() > first.matches(',').count() {
            b';'
        } else {
            b','
        };
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delim)
            .has_headers(false)
            .from_reader(content.as_bytes());
        reader
            .records()
            .take(5002)
            .map(|r| Ok(r?.iter().map(|x| x.trim().to_owned()).collect()))
            .collect::<Result<_>>()?
    } else {
        let mut file = open_workbook_auto(path)?;
        let sheet = file
            .worksheet_range_at(0)
            .context("No sheet in workbook.")??;
        sheet
            .rows()
            .take(5002)
            .map(|row| {
                row.iter()
                    .map(|x| x.to_string().trim().to_owned())
                    .collect()
            })
            .collect()
    };
    ensure!(
        (2..=5001).contains(&rows.len()) && rows[0].len() <= 100,
        "Use a header row and up to 5,000 clients."
    );
    Ok(json!(rows))
}
fn rows(b: &Book, kind: &str, period: &str) -> Result<Vec<Vec<String>>> {
    let mut out = vec![];
    let eur = |v: i64| format!("{:.2}", v as f64 / 100.);
    match kind {
        "clients" => {
            out.push(
                [
                    "Name",
                    "Billing name",
                    "Address",
                    "Email",
                    "Phone",
                    "Status",
                    "Source",
                    "Balance EUR",
                ]
                .map(String::from)
                .to_vec(),
            );
            for c in &b.clients {
                let due = b
                    .visits
                    .iter()
                    .filter(|v| v.client == c.id)
                    .map(|v| b.balances[&v.id])
                    .sum::<i64>();
                out.push(vec![
                    c.name.clone(),
                    c.recipient.clone(),
                    c.address.clone(),
                    c.email.clone(),
                    c.phone.clone(),
                    c.status.clone(),
                    c.source.clone(),
                    eur(due),
                ]);
            }
        }
        "report" => {
            out.push(
                [
                    "Date",
                    "Activity",
                    "Category",
                    "Earned EUR",
                    "Received EUR",
                    "Paid out EUR",
                    "VAT on fees EUR",
                ]
                .map(String::from)
                .to_vec(),
            );
            for v in b
                .visits
                .iter()
                .filter(|v| !v.void && v.date.starts_with(period))
            {
                out.push(vec![
                    v.date.clone(),
                    "Session".into(),
                    v.kind.clone(),
                    eur(v.gross),
                    String::new(),
                    String::new(),
                    eur(v.vat),
                ]);
            }
            for p in &b.payments {
                for (d, a) in [(&p.date, p.amount), (&p.reversed, -p.amount)] {
                    if !d.is_empty() && d.starts_with(period) {
                        out.push(vec![
                            d.clone(),
                            "Payment".into(),
                            p.method.clone(),
                            String::new(),
                            eur(a),
                            String::new(),
                            String::new(),
                        ]);
                    }
                }
            }
            for e in b
                .expenses
                .iter()
                .filter(|e| e.paid && e.date.starts_with(period))
            {
                out.push(vec![
                    e.date.clone(),
                    "Expense".into(),
                    e.category.clone(),
                    String::new(),
                    String::new(),
                    eur(e.amount),
                    String::new(),
                ]);
            }
            out[1..].sort_by(|a, b| a[0].cmp(&b[0]));
        }
        _ => bail!("Unknown export."),
    }
    Ok(out)
}

pub fn export(b: &Book, cmd: &Value) -> Result<Value> {
    let kind = field(cmd, "what")?;
    let ext = field(cmd, "format")?;
    if kind == "report" && ext == "pdf" {
        let period = field(cmd, "period")?;
        let bytes = crate::invoice::summary(
            period,
            field(cmd, "language")?,
            serde_json::from_value(cmd["totals"].clone())?,
        )?;
        let Some(path) = save(&format!("SessionLeaf-{period}.pdf"), "pdf")? else {
            return Ok(Value::Null);
        };
        atomic(&path, &bytes)?;
        return Ok(json!(true));
    }
    ensure!(matches!(ext, "csv" | "xlsx"), "Choose CSV or Excel.");
    let rows = rows(b, kind, cmd["period"].as_str().unwrap_or(""))?;
    let Some(path) = save(&format!("SessionLeaf-{kind}.{ext}"), ext)? else {
        return Ok(Value::Null);
    };
    atomic(&path, &encode(&rows, ext)?)?;
    Ok(json!(true))
}

fn encode(rows: &[Vec<String>], ext: &str) -> Result<Vec<u8>> {
    let bytes = if ext == "xlsx" {
        let mut wb = Workbook::new();
        let sheet = wb.add_worksheet();
        let header = Format::new().set_bold();
        let currency = Format::new().set_num_format("#,##0.00");
        for (i, row) in rows.iter().enumerate() {
            for (j, text) in row.iter().enumerate() {
                if i == 0 {
                    sheet.write_string_with_format(0, j as u16, text, &header)?;
                } else if rows[0][j].ends_with("EUR") && !text.is_empty() {
                    sheet.write_number_with_format(
                        i as u32,
                        j as u16,
                        text.parse::<f64>()?,
                        &currency,
                    )?;
                } else {
                    sheet.write_string(i as u32, j as u16, text)?;
                }
            }
        }
        sheet.autofit();
        wb.save_to_buffer()?
    } else {
        let mut csv = csv::Writer::from_writer(vec![0xef, 0xbb, 0xbf]);
        for row in rows {
            csv.write_record(row.iter().enumerate().map(|(i, x)| {
                if !rows[0][i].ends_with("EUR") && x.trim_start().starts_with(['=', '+', '-', '@'])
                {
                    format!("'{x}")
                } else {
                    x.clone()
                }
            }))?;
        }
        csv.into_inner()?
    };
    Ok(bytes)
}
pub fn attach(db: &mut Connection, id: &str) -> Result<()> {
    let Some(p) = FileDialog::new()
        .add_filter("Receipt", &["png", "jpg", "jpeg", "pdf"])
        .pick_file()
    else {
        return Ok(());
    };
    ensure!(
        p.metadata()?.len() <= 12_000_000,
        "Choose a receipt smaller than 12 MB."
    );
    let ext = extension(&p)?;
    let tx = db.transaction()?;
    let text: String = tx.query_row("SELECT body FROM expenses WHERE id=?1", [id], |r| r.get(0))?;
    let mut e: Expense = serde_json::from_str(&text)?;
    ensure!(!e.attachment, "A receipt already exists.");
    e.attachment = true;
    tx.execute(
        "UPDATE expenses SET body=?1,receipt=?2,extension=?3 WHERE id=?4",
        params![body(&e)?, std::fs::read(&p)?, ext, id],
    )?;
    tx.commit()?;
    Ok(())
}
fn extension(p: &Path) -> Result<String> {
    let ext = p
        .extension()
        .context("Select a receipt.")?
        .to_string_lossy()
        .to_lowercase();
    ensure!(
        matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "pdf"),
        "Choose a PDF, PNG or JPEG receipt."
    );
    Ok(ext)
}
pub fn receipt(db: &Connection, id: &str) -> Result<Value> {
    let (ext, bytes): (String, Vec<u8>) = db.query_row(
        "SELECT extension,receipt FROM expenses WHERE id=?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let ext = extension(Path::new(&format!("receipt.{ext}")))?;
    let Some(p) = save(&format!("Receipt.{ext}"), &ext)? else {
        return Ok(Value::Null);
    };
    atomic(&p, &bytes)?;
    Ok(json!(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::Vault;

    #[test]
    fn report_omits_client_data_and_uses_numeric_excel_cells() -> Result<()> {
        let v = Vault::demo()?;
        let mut b = snapshot(&v.db)?;
        b.clients[0].name = "=1+1".into();
        let clients = String::from_utf8(encode(&rows(&b, "clients", "")?, "csv")?)?;
        assert!(clients.contains("'=1+1"));
        let rows = rows(&b, "report", "")?;
        let report = String::from_utf8(encode(&rows, "csv")?)?;
        for c in b.clients {
            assert!(!report.contains(&c.name));
            assert!(!report.contains(&c.address));
        }
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("report.xlsx");
        std::fs::write(&path, encode(&rows, "xlsx")?)?;
        let sheet = open_workbook_auto(&path)?.worksheet_range_at(0).unwrap()?;
        assert_eq!(sheet.height(), rows.len());
        assert_eq!(
            sheet
                .rows()
                .skip(1)
                .filter(|r| matches!(r[4], calamine::Data::Float(_)))
                .count(),
            b.payments.len()
        );
        Ok(())
    }
}
