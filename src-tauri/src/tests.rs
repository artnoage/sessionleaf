use crate::{books::*, invoice, vault::Vault};
use anyhow::Result;
use serde_json::{Value, json};
use std::fs;
use tempfile::tempdir;

fn run(v: &mut Vault, mut cmd: Value) -> Result<String> {
    cmd["rev"] = json!(snapshot(&v.db)?.rev);
    cmd["token"] = json!(id());
    apply(&mut v.db, &cmd)
}
#[test]
fn encrypted_recovery_and_damaged_copy() -> Result<()> {
    let root = tempdir()?;
    let (mut v, key) = Vault::create(root.path(), "fixture passphrase")?;
    run(
        &mut v,
        json!({"kind":"client","data":{"name":"Encrypted test surname"}}),
    )?;
    v.db.execute(
        "UPDATE settings SET drafts=?1",
        [r#"{"editor":"draft only"}"#],
    )?;
    v.daily(true);
    assert!(v.last_backup().is_some(), "{}", v.warning);
    let path = root.path().join("test.sessionleaf");
    v.backup(&path)?;
    let mut blob = fs::read(&path)?;
    for s in ["Encrypted test surname", "SQLite format", "draft only"] {
        assert!(!blob.windows(s.len()).any(|w| w == s.as_bytes()));
    }
    drop(v);
    assert!(Vault::unlock(root.path(), "other password", None).is_err());
    let v = Vault::unlock(root.path(), &key, Some("new passphrase"))?;
    assert_eq!(snapshot(&v.db)?.clients.len(), 1);
    drop(v);
    let mut v = Vault::unlock(root.path(), "new passphrase", None)?;
    v.moved(true)?;
    drop(v);
    assert!(Vault::unlock(root.path(), "new passphrase", None)?.moved);
    let dest = tempdir()?;
    assert!(Vault::restore(dest.path(), &path, "wrong", None).is_err());
    let v = Vault::restore(dest.path(), &path, "fixture passphrase", None)?;
    assert!(!v.moved);
    assert_eq!(snapshot(&v.db)?.drafts["editor"], "draft only");
    drop(v);
    blob[250] ^= 1;
    fs::write(&path, blob)?;
    assert!(Vault::restore(dest.path(), &path, "fixture passphrase", None).is_err());
    assert_eq!(
        snapshot(&Vault::unlock(dest.path(), "fixture passphrase", None)?.db)?
            .clients
            .len(),
        1
    );
    Ok(())
}

#[test]
fn render_all_languages() -> Result<()> {
    let v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    for lng in ["de", "en", "el"] {
        let mut bill = b.invoices[0].clone();
        bill.language = lng.into();
        bill.recipient = "Ελένη Μύλλερ".into();
        bill.lines = vec![bill.lines[0].clone(); 9];
        bill.gross *= 9;
        let pdf = invoice::render(&bill, false)?;
        assert!(pdf.starts_with(b"%PDF-"));
        if let Ok(folder) = std::env::var("SESSIONLEAF_TEST_OUTPUT") {
            fs::write(
                std::path::Path::new(&folder).join(format!("sample-{lng}.pdf")),
                pdf,
            )?;
        }
    }
    Ok(())
}

fn bill_bytes(v: &Vault, id: &str) -> Result<Vec<u8>> {
    Ok(v.db.query_row("SELECT pdf FROM invoices WHERE id=?1", [id], |r| r.get(0))?)
}
fn new_visit(client: &str, fee: i64, day: &str) -> Value {
    json!({"kind":"session","client":client,"date":day,"service":{"name":"Individual","fee":fee,"minutes":50},"status":"completed"})
}
fn issue(v: &mut Vault, ids: &[String]) -> Result<String> {
    let preview = snapshot(&v.db)?.bill(ids, "de")?;
    run(
        v,
        json!({"kind":"issue","ids":ids,"language":"de","preview":preview}),
    )
}
#[test]
fn two_sessions_one_transfer_and_reissue() -> Result<()> {
    let mut v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    let c = &b.clients[0].id;
    let ids = [
        run(&mut v, new_visit(c, 6000, &today()))?,
        run(&mut v, new_visit(c, 6000, &today()))?,
    ];
    let stale = snapshot(&v.db)?.bill(&ids, "de")?;
    let p = run(
        &mut v,
        json!({"kind":"payment","method":"Transfer","client":c,"date":today(),"ids":ids,"amount":10000}),
    )?;
    assert!(
        run(
            &mut v,
            json!({"kind":"issue","ids":ids,"language":"de","preview":stale})
        )
        .is_err()
    );
    let invoices = issue(&mut v, &ids)?;
    let before = bill_bytes(&v, &invoices)?;
    let b = snapshot(&v.db)?;
    let saved = b.invoices.last().unwrap();
    assert_eq!((saved.gross, saved.paid), (12000, 10000));
    assert_eq!(b.balances[&ids[0]], 0);
    assert_eq!(b.balances[&ids[1]], 2000);
    assert!(issue(&mut v, &ids).is_err());
    assert!(run(&mut v, json!({"kind":"void","id":ids[1]})).is_err());
    let mut c = b.clients[0].clone();
    c.address = "Changed for test".into();
    run(&mut v, json!({"kind":"client","data":c}))?;
    assert_eq!(bill_bytes(&v, &invoices)?, before);
    run(&mut v, json!({"kind":"cancel","id":invoices}))?;
    assert_eq!(bill_bytes(&v, &invoices)?, before);
    let replacement = issue(&mut v, &ids)?;
    assert_ne!(replacement, invoices);
    let next = snapshot(&v.db)?;
    assert_eq!(next.invoices.last().unwrap().address, c.address);
    assert_eq!(next.payments.len(), b.payments.len());
    assert_eq!(next.practice.next, b.practice.next + 2);
    run(&mut v, json!({"kind":"reverse","id":p}))?;
    let after = snapshot(&v.db)?;
    assert_eq!(after.balances[&ids[0]], 6000);
    assert_eq!(after.balances[&ids[1]], 6000);
    Ok(())
}

#[test]
fn delivered_once_and_credits_never_duplicate_money() -> Result<()> {
    let mut v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    let c = &b.clients[0].id;
    let cmd = json!({"kind":"payment","date":today(),"amount":10000,"method":"Transfer","client":c,"ids":[],"advance":true,"token":id(),"rev":b.rev});
    assert_eq!(apply(&mut v.db, &cmd)?, apply(&mut v.db, &cmd)?);
    let visit = run(&mut v, new_visit(c, 6000, &today()))?;
    let other = &b.visits[1].id;
    assert!(run(&mut v,json!({"kind":"payment","date":today(),"amount":6000,"method":"Transfer","client":c,"ids":[visit,other]})).is_err());
    let stable = snapshot(&v.db)?;
    assert_eq!(stable.balances[&visit], 6000);
    assert_eq!(stable.payments.len(), b.payments.len() + 1);
    run(
        &mut v,
        json!({"kind":"payment","date":today(),"amount":6000,"method":"credit","client":c,"ids":[visit]}),
    )?;
    let end = snapshot(&v.db)?;
    assert_eq!(end.payments.len(), stable.payments.len());
    assert_eq!(end.balances[&visit], 0);
    assert_eq!(end.credits[c], 4000);
    Ok(())
}

#[test]
fn tax_cutover_gross_net_and_exemption() -> Result<()> {
    let mut v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    let c = &b.clients[0].id;
    let mut p = b.practice;
    p.change = "2024-01-01".into();
    run(&mut v, json!({"kind":"settings","data":p}))?;
    let old = run(&mut v, new_visit(c, 6000, "2023-12-28"))?;
    run(
        &mut v,
        json!({"kind":"payment","date":"2024-01-05","amount":6000,"method":"Transfer","client":c,"ids":[old]}),
    )?;
    run(&mut v, new_visit(c, 6000, "2024-01-01"))?;
    let mut net = new_visit(c, 6000, "2024-01-01");
    net["service"]["net"] = json!(true);
    run(&mut v, net.clone())?;
    net["service"]["exempt"] = json!(true);
    run(&mut v, net)?;
    let b = snapshot(&v.db)?;
    let last = &b.visits[b.visits.len() - 4..];
    assert_eq!(
        last.iter().map(|x| (x.gross, x.vat)).collect::<Vec<_>>(),
        vec![(6000, 0), (6000, 958), (7140, 1140), (6000, 0)]
    );
    assert_eq!(b.bill(&[old], "de")?.lines[0].tax, "small");
    Ok(())
}

#[test]
fn threshold_crossing_in_start_year_and_later() -> Result<()> {
    let mut v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    let c = &b.clients[0].id;
    let mut p = b.practice;
    p.started = "2020-01-01".into();
    p.rule_year = 2020;
    p.opening = p.first_limit;
    p.cutoff = "2020-12-01".into();
    run(&mut v, json!({"kind":"settings","data":p}))?;
    assert_eq!(snapshot(&v.db)?.tax_info["crossed"], false);
    let visit = run(&mut v, new_visit(c, 1, "2020-12-02"))?;
    run(
        &mut v,
        json!({"kind":"payment","method":"Transfer","client":c,"date":"2020-12-02","ids":[visit],"amount":1}),
    )?;
    let crossed = snapshot(&v.db)?;
    assert_eq!(crossed.tax_info["crossed"], true);
    assert!(crossed.bill(std::slice::from_ref(&visit), "en").is_err());
    p.started = "2019-01-01".into();
    run(&mut v, json!({"kind":"settings","data":p}))?;
    let after = snapshot(&v.db)?;
    assert_eq!(after.tax_info["nextYear"], true);
    assert_eq!(after.tax_info["crossed"], false);
    assert!(after.bill(&[visit], "en").is_ok());
    p.opening = p.current_limit;
    run(&mut v, json!({"kind":"settings","data":p}))?;
    assert_eq!(snapshot(&v.db)?.tax_info["crossed"], true);
    Ok(())
}

#[test]
fn failed_render_rolls_back_number_and_session_claim() -> Result<()> {
    let mut v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    let mut c = b.clients[0].clone();
    c.address = "1\n2\n3\n4\n5\n6\n7".into();
    run(&mut v, json!({"kind":"client","data":c}))?;
    let visit = run(&mut v, new_visit(&c.id, 5000, &today()))?;
    assert!(issue(&mut v, std::slice::from_ref(&visit)).is_err());
    let next = snapshot(&v.db)?;
    assert_eq!(next.practice.next, b.practice.next);
    assert!(!next.billed(&visit));
    Ok(())
}

#[test]
fn transfer_includes_original_pdf_receipt_and_outstanding_balances() -> Result<()> {
    let source = tempdir()?;
    let (mut original, _) = Vault::create(source.path(), "transfer example")?;
    sample(&mut original.db)?;
    let receipt = b"%PDF-1.7 illustrative attachment";
    original.db.execute(
        "UPDATE expenses SET receipt=?1, extension='pdf'",
        [receipt.as_slice()],
    )?;
    let b = snapshot(&original.db)?;
    let invoice = &b.invoices[0].id;
    let original_doc = bill_bytes(&original, invoice)?;
    let transfer = source.path().join("transfer.sessionleaf");
    original.backup(&transfer)?;
    original.moved(true)?;
    let dest = tempdir()?;
    let restored = Vault::restore(dest.path(), &transfer, "transfer example", None)?;
    assert!(!restored.moved && original.moved);
    assert_eq!(snapshot(&restored.db)?.balances, b.balances);
    assert_eq!(bill_bytes(&restored, invoice)?, original_doc);
    let restored_receipt: Vec<u8> = restored.db.query_row(
        "SELECT receipt FROM expenses WHERE extension='pdf'",
        [],
        |row| row.get(0),
    )?;
    assert_eq!(restored_receipt, receipt);
    Ok(())
}

#[test]
fn duplicate_import_rolls_back_every_row_and_delayed_draft_cannot_return() -> Result<()> {
    let root = tempdir()?;
    let mut desktop = super::Desktop::new(root.path().to_owned())?;
    let book = desktop.run(&json!({"kind":"demo"}))?["book"].clone();
    let rev = &book["rev"];
    let mut cmd = json!({"kind":"import","token":id(),"rev":rev,"clearDraft":true,
       "data":[{"name":"Sample A"},{"name":" sample a "}]});
    assert!(desktop.run(&cmd).is_err());
    let after = desktop.run(&json!({"kind":"get"}))?;
    assert_eq!(after["book"]["clients"], book["clients"]);
    let delayed = json!({"kind":"draft","data":{"kind":"editClient","data":{}},"rev":rev});
    desktop.run(&delayed)?;
    assert_eq!(
        desktop.run(&json!({"kind":"get"}))?["book"]["drafts"]["kind"],
        "editClient"
    );
    cmd["data"] = json!([{"name":"Sample A"}]);
    desktop.run(&cmd)?;
    desktop.run(&delayed)?;
    assert_eq!(
        desktop.run(&json!({"kind":"get"}))?["book"]["drafts"],
        json!({})
    );
    Ok(())
}

#[test]
fn explicit_tax_review_preserves_a_payment_made_before_configuration() -> Result<()> {
    let mut v = Vault::demo()?;
    let b = snapshot(&v.db)?;
    let c = &b.clients[0].id;
    let mut p = b.practice;
    p.tax.clear();
    run(&mut v, json!({"kind":"settings","data":p}))?;
    let visit = run(&mut v, new_visit(c, 6000, &today()))?;
    run(
        &mut v,
        json!({"kind":"payment","method":"Transfer","client":c,"date":today(),"ids":[visit],"amount":6000}),
    )?;
    let count = snapshot(&v.db)?.payments.len();
    p.tax = "vat".into();
    run(&mut v, json!({"kind":"settings","data":p}))?;
    let preview = snapshot(&v.db)?.bill(std::slice::from_ref(&visit), "de")?;
    assert!(preview.review_tax);
    assert_eq!(
        (preview.vat, preview.gross, preview.paid),
        (958, 6000, 6000)
    );
    let mut request = json!({"kind":"issue","ids":[visit],"language":"de","preview":preview});
    assert!(run(&mut v, request.clone()).is_err());
    request["confirmed"] = json!(true);
    run(&mut v, request)?;
    let after = snapshot(&v.db)?;
    assert_eq!(after.visits.last().unwrap().vat, 958);
    assert_eq!(after.payments.len(), count);
    assert_eq!(after.balances[&visit], 0);
    Ok(())
}

#[test]
fn print_only_aggregate_financial_data() -> Result<()> {
    let mut totals = json!({"received":10000,"earned":12000,"vat":0,"business":14500,"expenses":15000,"outstanding":2000,"cash":-5000,"average":6000,"sessions":2,"cancelled":1});
    for lng in ["en", "de", "el"] {
        let pdf = invoice::summary("2026-12", lng, serde_json::from_value(totals.clone())?)?;
        assert!(pdf.starts_with(b"%PDF-"));
        if let Ok(folder) = std::env::var("SESSIONLEAF_TEST_OUTPUT") {
            fs::write(
                std::path::Path::new(&folder).join(format!("summary-{lng}.pdf")),
                pdf,
            )?;
        }
    }
    totals["items"] = json!([{"name":"Not for export"}]);
    assert!(serde_json::from_value::<invoice::Totals>(totals).is_err());
    Ok(())
}

#[test]
fn remember_first_rate_and_require_explicit_charge_for_no_shows() -> Result<()> {
    let mut v = Vault::demo()?;
    let c = run(
        &mut v,
        json!({"kind":"client","data":{"name":"Sample client"}}),
    )?;
    let mut session = new_visit(&c, 6000, &today());
    session["rememberRate"] = json!(true);
    run(&mut v, session.clone())?;
    session["status"] = json!("no-show");
    let free = run(&mut v, session.clone())?;
    session["chargeNoShow"] = json!(true);
    let charged = run(&mut v, session)?;
    let b = snapshot(&v.db)?;
    assert_eq!(b.balances[&free], 0);
    assert_eq!(b.balances[&charged], 6000);
    let c = b.clients.last().unwrap();
    assert_eq!(c.rates.len(), 1);
    assert_eq!(c.rates[0].fee, 6000);
    assert_eq!(c.rates[0].effective, today());
    Ok(())
}
