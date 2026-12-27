use crate::books::{Bill, date};
use anyhow::{Context, Result, ensure};
use krilla::{
    Document,
    color::rgb,
    geom::{PathBuilder, Point},
    page::PageSettings,
    paint::Fill,
    surface::Surface,
    text::{Font, TextDirection},
};
use std::collections::BTreeMap;

const REGULAR: &[u8] = include_bytes!("../fonts/NotoSans-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../fonts/NotoSans-SemiBold.ttf");

struct Type {
    font: Font,
    metrics: ttf_parser::Face<'static>,
}
impl Type {
    fn new(data: &'static [u8]) -> Result<Self> {
        Ok(Self {
            font: Font::new(data.into(), 0).context("PDF font missing.")?,
            metrics: ttf_parser::Face::parse(data, 0)
                .ok()
                .context("Unreadable PDF font.")?,
        })
    }
    fn width(&self, text: &str, size: f32) -> Result<f32> {
        let mut units = 0.;
        for c in text.chars() {
            let g=self.metrics.glyph_index(c).context("An invoice character is unavailable in the bundled font. Remove symbols such as emoji.")?;
            units += self.metrics.glyph_hor_advance(g).unwrap_or_default() as f32;
        }
        Ok(units * size / self.metrics.units_per_em() as f32)
    }
    fn line(
        &self,
        s: &mut Surface,
        x: f32,
        y: f32,
        size: f32,
        width: f32,
        text: &str,
    ) -> Result<()> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let w = self.width(&text, size)?;
        let scale = (width.abs() / w.max(0.1)).min(1.0);
        ensure!(
            scale * size >= 7.0,
            "Invoice text is too long to print. Shorten the longest field."
        );
        let pos = if width < 0.0 { x - w * scale } else { x };
        s.draw_text(
            Point::from_xy(pos, y),
            self.font.clone(),
            size * scale,
            &text,
            false,
            TextDirection::Auto,
        );
        Ok(())
    }
    fn block(
        &self,
        s: &mut Surface,
        x: f32,
        y: f32,
        width: f32,
        count: usize,
        text: &str,
    ) -> Result<()> {
        let mut i = 0;
        for paragraph in text.lines() {
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                if !line.is_empty() && self.width(&format!("{line} {word}"), 10.)? > width {
                    self.line(s, x, y + i as f32 * 14., 10., width, &line)?;
                    i += 1;
                    line.clear();
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
            self.line(s, x, y + i as f32 * 14., 10., width, &line)?;
            i += 1;
        }
        ensure!(
            i <= count,
            "Address or invoice footer is too long. Please shorten it."
        );
        Ok(())
    }
}
fn ink(s: &mut Surface, r: u8, g: u8, b: u8) {
    s.set_fill(Some(Fill {
        paint: rgb::Color::new(r, g, b).into(),
        ..Default::default()
    }));
}
fn rule(s: &mut Surface, y: f32) {
    let mut p = PathBuilder::new();
    p.move_to(48., y);
    p.line_to(547., y);
    p.line_to(547., y + 0.7);
    p.line_to(48., y + 0.7);
    p.close();
    ink(s, 191, 206, 198);
    s.draw_path(&p.finish().unwrap());
    ink(s, 35, 57, 51);
}
pub fn render(b: &Bill, cancel: bool) -> Result<Vec<u8>> {
    let mut doc = Document::new();
    let reg = Type::new(REGULAR)?;
    let bold = Type::new(BOLD)?;
    let t = |de, en, el| match b.language.as_str() {
        "el" => el,
        "en" => en,
        _ => de,
    };
    let d = |day: &str| -> Result<String> { Ok(date(day)?.format("%d.%m.%Y").to_string()) };
    let money = |n: i64| {
        let v = if cancel { -n } else { n };
        format!(
            "{}{}{}{:02} €",
            if v < 0 { "−" } else { "" },
            v.abs() / 100,
            t(",", ".", ","),
            v.abs() % 100
        )
    };
    let mut rates = BTreeMap::new();
    for v in &b.lines {
        let sum = rates.entry((v.rate, v.tax.as_str())).or_insert((0, 0));
        sum.0 += v.gross - v.vat;
        sum.1 += v.vat;
    }
    ensure!(
        rates.len() <= 3,
        "Please split the invoice by tax treatment."
    );
    let pages = b.lines.chunks(7);
    let total = pages.len();
    for (i, lines) in pages.enumerate() {
        let mut page = doc.start_page_with(PageSettings::from_wh(595.28, 841.89).unwrap());
        let mut s = page.surface();
        ink(&mut s, 19, 76, 62);
        let title = if cancel {
            t("Stornorechnung", "Cancellation", "Ακυρωτικό")
        } else {
            t("Rechnung", "Invoice", "Τιμολόγιο")
        };
        bold.line(&mut s, 48., 69., 27., 260., title)?;
        let number = if cancel { &b.correction } else { &b.number };
        bold.line(&mut s, 547., 65., 15., -220., number)?;
        let issued = if cancel { &b.cancelled } else { &b.issued };
        reg.line(
            &mut s,
            547.,
            86.,
            10.,
            -230.,
            &format!("{}  {}", t("Datum", "Issued", "Ημερομηνία"), d(issued)?),
        )?;
        if cancel {
            reg.line(
                &mut s,
                48.,
                88.,
                10.,
                275.,
                &format!(
                    "{} {} · {}",
                    t("Zu Rechnung", "For invoice", "Για τιμολόγιο"),
                    b.number,
                    d(&b.issued)?
                ),
            )?;
        }
        rule(&mut s, 106.);
        for (x, label, name, address) in [
            (48., t("Von", "From", "Εκδότης"), &b.issuer, &b.from_address),
            (
                314.,
                t("An", "Bill to", "Πελάτης"),
                &b.recipient,
                &b.address,
            ),
        ] {
            bold.line(&mut s, x, 132., 9., 232., label)?;
            bold.line(&mut s, x, 153., 12., 232., name)?;
            reg.block(&mut s, x, 171., 232., 5, address)?;
        }
        reg.line(
            &mut s,
            48.,
            249.,
            9.,
            265.,
            &format!(
                "{}  {}",
                t("Steuer-Nr. / USt-IdNr.", "Tax / VAT ID", "ΑΦΜ"),
                b.tax_id
            ),
        )?;
        reg.line(&mut s, 547., 249., 9., -224., &b.email)?;
        let mut y = 292.;
        for (x, w, label) in [
            (48., 86., t("Datum", "Date", "Ημερομηνία")),
            (142., 208., t("Leistung", "Service", "Υπηρεσία")),
            (376., 58., t("USt.", "VAT", "ΦΠΑ")),
            (547., -100., t("Betrag", "Amount", "Ποσό")),
        ] {
            bold.line(&mut s, x, y, 10., w, label)?;
        }
        rule(&mut s, y + 10.);
        for v in lines {
            y += 28.;
            let what = if v.kind == "completed" {
                format!("{} · {} min", v.service, v.minutes)
            } else {
                format!(
                    "{} · {}",
                    t("Ausfallhonorar", "Cancellation fee", "Ακύρωση"),
                    v.service
                )
            };
            reg.line(&mut s, 48., y, 10., 86., &d(&v.date)?)?;
            reg.line(&mut s, 142., y, 10., 218., &what)?;
            let rate = if v.rate == 0 {
                "—".into()
            } else {
                format!("{} %", v.rate as f64 / 100.)
            };
            reg.line(&mut s, 376., y, 10., 56., &rate)?;
            reg.line(&mut s, 547., y, 10., -103., &money(v.gross))?;
        }
        rule(&mut s, y + 14.);
        if i + 1 == total {
            y += 39.;
            for ((rate, kind), (net, vat)) in &rates {
                let desc = match *kind {
                    "small" => t(
                        "Steuerbefreiung für Kleinunternehmer gemäß § 19 UStG",
                        "VAT exempt under the small business scheme (§ 19 UStG)",
                        "Απαλλαγή μικρών επιχειρήσεων (§ 19 UStG)",
                    )
                    .to_owned(),
                    "exempt" => t(
                        "Umsatzsteuerfrei gemäß § 4 Nr. 14 Buchst. a UStG",
                        "VAT exempt under § 4 no. 14(a) UStG",
                        "Απαλλαγή ΦΠΑ βάσει § 4 αρ. 14α UStG",
                    )
                    .to_owned(),
                    _ => format!(
                        "{}  {}     +     {} % {}  {}",
                        t("Netto", "Net", "Καθαρή αξία"),
                        money(*net),
                        *rate as f64 / 100.,
                        t("USt.", "VAT", "ΦΠΑ"),
                        money(*vat)
                    ),
                };
                reg.line(&mut s, 48., y, 10., 386., &desc)?;
                reg.line(&mut s, 547., y, 10., -107., &money(*net + *vat))?;
                y += 19.;
            }
            ink(&mut s, 19, 76, 62);
            bold.line(
                &mut s,
                48.,
                y + 8.,
                14.,
                250.,
                t("Gesamtbetrag", "Total", "Σύνολο"),
            )?;
            bold.line(&mut s, 547., y + 8., 14., -201., &money(b.gross))?;
            if !cancel {
                y += 34.;
                if b.paid > 0 {
                    reg.line(
                        &mut s,
                        48.,
                        y,
                        11.,
                        275.,
                        t("Bereits gezahlt", "Already paid", "Έχει πληρωθεί"),
                    )?;
                    reg.line(&mut s, 547., y, 11., -150., &money(b.paid))?;
                    y += 20.;
                }
                let due = if b.gross == b.paid {
                    t("Bezahlt", "Paid in full", "Εξοφλήθηκε").into()
                } else {
                    format!(
                        "{} {}",
                        t("Zu zahlen bis", "Due by", "Πληρωμή έως"),
                        d(&b.due)?
                    )
                };
                bold.line(&mut s, 48., y, 11., 270., &due)?;
                bold.line(&mut s, 547., y, 11., -190., &money(b.gross - b.paid))?;
                if !b.iban.is_empty() {
                    reg.line(
                        &mut s,
                        48.,
                        y + 28.,
                        10.,
                        485.,
                        &format!("IBAN   {}     ·     {}", b.iban, b.number),
                    )?;
                }
                reg.block(&mut s, 48., y + 54., 480., 4, &b.footer)?;
            }
        }
        rule(&mut s, 776.);
        reg.line(
            &mut s,
            48.,
            798.,
            9.,
            400.,
            &format!("{}   ·   {}", b.issuer, number),
        )?;
        reg.line(
            &mut s,
            547.,
            798.,
            9.,
            -80.,
            &format!("{} / {}", i + 1, total),
        )?;
        s.finish();
        page.finish();
    }
    doc.finish()
        .map_err(|_| anyhow::anyhow!("Could not render the PDF."))
}

// The client list and any free text stay out of the printable financial summary.
// These are the exact integer totals used by the period view.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Totals {
    earned: i64,
    received: i64,
    outstanding: i64,
    vat: i64,
    business: i64,
    expenses: i64,
    cash: i64,
    sessions: u32,
    average: i64,
    cancelled: u32,
}
pub fn summary(period: &str, language: &str, totals: Totals) -> Result<Vec<u8>> {
    let first = match period.len() {
        4 => format!("{period}-01-01"),
        7 => format!("{period}-01"),
        _ => anyhow::bail!("Choose a report month or year."),
    };
    date(&first)?;
    let t = |de, en, el| match language {
        "el" => el,
        "de" => de,
        _ => en,
    };
    let eur = |v: i64| {
        format!(
            "{}{}{}{:02} €",
            if v < 0 { "−" } else { "" },
            v.unsigned_abs() / 100,
            t(",", ".", ","),
            v.unsigned_abs() % 100
        )
    };
    let mut doc = Document::new();
    let reg = Type::new(REGULAR)?;
    let bold = Type::new(BOLD)?;
    let mut page = doc.start_page_with(PageSettings::from_wh(595.28, 841.89).unwrap());
    let mut s = page.surface();
    ink(&mut s, 19, 76, 62);
    bold.line(&mut s, 48., 63., 14., 250., "SessionLeaf")?;
    bold.line(&mut s, 547., 63., 14., -200., period)?;
    bold.line(
        &mut s,
        48.,
        116.,
        26.,
        490.,
        t("Finanzübersicht", "Financial summary", "Οικονομική σύνοψη"),
    )?;
    let rows = [
        (
            t(
                "Abgeschlossene Sitzungen",
                "Completed sessions",
                "Ολοκληρωμένες συνεδρίες",
            ),
            totals.sessions.to_string(),
        ),
        (
            t(
                "Absagen und Ausfälle",
                "Cancellations and no-shows",
                "Ακυρώσεις και απουσίες",
            ),
            totals.cancelled.to_string(),
        ),
        (
            t("Durchschnittshonorar", "Average session fee", "Μέση αμοιβή"),
            eur(totals.average),
        ),
        (
            t("Honorare brutto", "Fees earned, gross", "Μικτές αμοιβές"),
            eur(totals.earned),
        ),
        (
            t(
                "Enthaltene Umsatzsteuer",
                "VAT included in fees",
                "ΦΠΑ αμοιβών",
            ),
            eur(totals.vat),
        ),
        (
            t(
                "Offen zum Periodenende",
                "Outstanding at period end",
                "Ανεξόφλητα στο τέλος της περιόδου",
            ),
            eur(totals.outstanding),
        ),
        (
            t("Zahlungseingänge", "Payments received", "Εισπράξεις"),
            eur(totals.received),
        ),
        (
            t(
                "Betriebsausgaben",
                "Business expenses",
                "Επαγγελματικές δαπάνες",
            ),
            eur(totals.business),
        ),
        (
            t("Sonstige Abflüsse", "Other outflows", "Λοιπές εκροές"),
            eur(totals
                .expenses
                .checked_sub(totals.business)
                .context("Invalid totals.")?),
        ),
        (
            t("Netto-Geldfluss", "Net cash flow", "Καθαρή ταμειακή ροή"),
            eur(totals.cash),
        ),
    ];
    let mut y = 160.;
    for (i, (caption, value)) in rows.iter().enumerate() {
        if i == 0 || i == 3 || i == 6 || i == 9 {
            rule(&mut s, y);
            y += 15.;
        }
        y += 29.;
        let face = if i == 9 { &bold } else { &reg };
        face.line(&mut s, 48., y, 12., 322., caption)?;
        bold.line(&mut s, 547., y, 12., -165., value)?;
        y += 12.;
    }
    rule(&mut s, 737.);
    reg.block(&mut s,48.,760.,496.,3,t(
        "Honorare nach Leistungsdatum, Zahlungen und Ausgaben nach Zahlungsdatum. Ohne Klientendaten. Nur zur Übersicht.",
        "Fees follow service dates. Receipts and outflows follow payment dates. For internal review. Client details omitted.",
        "Οι αμοιβές ακολουθούν τις ημερομηνίες συνεδριών. Εισπράξεις και δαπάνες βάσει ημερομηνίας πληρωμής. Χωρίς στοιχεία πελατών."))?;
    s.finish();
    page.finish();
    doc.finish()
        .map_err(|_| anyhow::anyhow!("Could not render the summary."))
}
