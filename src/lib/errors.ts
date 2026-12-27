// Match user-facing validation messages. Keep unexpected errors intact for diagnostics.
const messages: Record<string, [string, string]> = {
  'Complete your invoice settings first.': [
    'Ergänze zuerst deine Rechnungsdaten.',
    'Συμπληρώστε πρώτα τα στοιχεία τιμολόγησης.',
  ],
  'Add the billing address to this client first.': [
    'Ergänze zuerst die Rechnungsanschrift.',
    'Συμπληρώστε πρώτα τη διεύθυνση χρέωσης του πελάτη.',
  ],
  'Only German private recipients are supported here. Review platform, business or foreign invoices separately.':
    [
      'Hier sind nur Rechnungen an Privatpersonen in Deutschland möglich. Andere Fälle bitte separat prüfen.',
      'Υποστηρίζονται μόνο ιδιώτες στη Γερμανία. Ελέγξτε τις άλλες περιπτώσεις χωριστά.',
    ],
  'Enter your business start date in the VAT settings.': [
    'Ergänze das Gründungsdatum in den Umsatzsteuereinstellungen.',
    'Δώστε την ημερομηνία έναρξης στις ρυθμίσεις ΦΠΑ.',
  ],
  'Review the small-business turnover limits before issuing this invoice.': [
    'Prüfe vor der Ausstellung die Kleinunternehmergrenzen.',
    'Ελέγξτε τα όρια εσόδων μικρών επιχειρήσεων πριν από την έκδοση.',
  ],
  'Check VAT rates and limits.': [
    'Steuersatz und Grenzen prüfen.',
    'Ελέγξτε τον συντελεστή ΦΠΑ και τα όρια.',
  ],
  'Opening receipts need a cutoff date in the selected year.': [
    'Für Anfangswerte einen Stichtag im gewählten Jahr angeben.',
    'Για τα αρχικά έσοδα δώστε ημερομηνία εντός του επιλεγμένου έτους.',
  ],
  'This net price needs a fee review. Edit the session before issuing.': [
    'Bitte vor der Rechnung den Nettopreis der Sitzung prüfen und anpassen.',
    'Ελέγξτε την καθαρή τιμή και διορθώστε τη συνεδρία πριν από την έκδοση.',
  ],
  'Invoice number already used. Update your numbering.': [
    'Diese Nummer wurde bereits verwendet. Rechnungsnummern prüfen.',
    'Ο αριθμός χρησιμοποιείται ήδη. Ελέγξτε την αρίθμηση.',
  ],
  'Choose a new invoice number.': [
    'Wähle eine neue Rechnungsnummer.',
    'Επιλέξτε νέο αριθμό τιμολογίου.',
  ],
  'Invoice has changed. Preview it again.': [
    'Die Rechnung hat sich geändert. Öffne die Vorschau erneut.',
    'Το τιμολόγιο άλλαξε. Ανοίξτε ξανά την προεπισκόπηση.',
  ],
  'Incorrect password or damaged file.': [
    'Passwort falsch oder Datei beschädigt.',
    'Λάθος κωδικός ή κατεστραμμένο αρχείο.',
  ],
  'Check your recovery key.': [
    'Prüfe deinen Wiederherstellungsschlüssel.',
    'Ελέγξτε το κλειδί ανάκτησης.',
  ],
  'Check the recovery key or try another backup.': [
    'Schlüssel prüfen oder andere Sicherung versuchen.',
    'Ελέγξτε το κλειδί ή δοκιμάστε άλλο αντίγραφο.',
  ],
  'Incorrect recovery key or damaged backup. Original practice unchanged.': [
    'Schlüssel falsch oder Sicherung beschädigt. Deine Daten bleiben unverändert.',
    'Λάθος κλειδί ή κατεστραμμένο αντίγραφο. Τα αρχικά δεδομένα παραμένουν ανέπαφα.',
  ],
  'Backup failed. Check your backup folder and available space.': [
    'Sicherung fehlgeschlagen. Zielordner und Speicherplatz prüfen.',
    'Αποτυχία αντιγράφου. Ελέγξτε τον φάκελο και τον διαθέσιμο χώρο.',
  ],
  'Insufficient credit on this date.': [
    'An diesem Tag reicht das Guthaben nicht aus.',
    'Ανεπαρκές υπόλοιπο για αυτήν την ημερομηνία.',
  ],
  'Enter a service and a duration between 1 and 1440 minutes.': [
    'Leistung und Dauer zwischen 1 und 1440 Minuten eingeben.',
    'Δώστε υπηρεσία και διάρκεια μεταξύ 1 και 1440 λεπτών.',
  ],
  'Address or invoice footer is too long. Please shorten it.': [
    'Anschrift oder Fußzeile ist zu lang. Bitte kürzen.',
    'Συντομεύστε τη διεύθυνση ή το υποσέλιδο.',
  ],
  'Invoice text is too long to print. Shorten the longest field.': [
    'Der Rechnungstext ist zu lang. Kürze das längste Feld.',
    'Το κείμενο είναι πολύ μεγάλο. Συντομεύστε το μεγαλύτερο πεδίο.',
  ],
};
export function localError(error: unknown, lang: string) {
  const key = String(error);
  const texts = messages[key];
  return texts && lang === 'de' ? texts[0] : texts && lang === 'el' ? texts[1] : key;
}
