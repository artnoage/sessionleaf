<script lang="ts">
  import { ui, t, money } from './lib/desk.svelte';
  import type { Practice } from './lib/types';
  import Cash from './Cash.svelte';
  let p = $derived(ui.form as Practice);
  let options = $derived([
    ['small', t('Small business · §19', 'Kleinunternehmer · §19', 'Μικρή επιχείρηση · §19')],
    ['vat', t('Regular VAT', 'Regelbesteuerung', 'Κανονικό ΦΠΑ')],
  ]);
  function save(e: SubmitEvent) {
    e.preventDefault();
    ui.commit(
      { kind: 'settings', data: p },
      t('Settings saved', 'Einstellungen gespeichert', 'Αποθηκεύτηκαν οι ρυθμίσεις'),
    );
  }
</script>

<form class="stack" onsubmit={save}>
  <div class="grid2">
    <label>
      {t('Full professional name', 'Vollständiger Name', 'Πλήρες όνομα')}<input
        bind:value={p.name}
        maxlength="100"
      />
    </label>
    <label>Email<input type="email" bind:value={p.email} /></label>
  </div>
  <label>
    {t('Business address', 'Praxisanschrift', 'Διεύθυνση γραφείου')}<textarea
      bind:value={p.address}
      rows="3"></textarea>
  </label>
  <div class="grid2">
    <label>
      {t('Tax number or VAT ID', 'Steuernummer oder USt-IdNr.', 'ΑΦΜ ή αριθμός ΦΠΑ')}<input
        bind:value={p.tax_id}
        maxlength="40"
      />
    </label>
    <label>IBAN<input bind:value={p.iban} maxlength="44" /></label>
    <label>{t('Invoice prefix', 'Nummernpräfix', 'Πρόθεμα')}<input bind:value={p.prefix} /></label>
    <label>
      {t('Next invoice number', 'Nächste Nummer', 'Επόμενος αριθμός')}<input
        type="number"
        min="1"
        bind:value={p.next}
        required
      />
    </label>
    <label>
      {t('Days to pay', 'Zahlungsfrist in Tagen', 'Ημέρες πληρωμής')}<input
        type="number"
        min="0"
        max="365"
        bind:value={p.days}
        required
      />
    </label>
    <label>
      {t('Invoice language', 'Rechnungssprache', 'Γλώσσα τιμολογίου')}<select bind:value={p.language}>
        <option value="de">Deutsch</option><option value="en">English</option><option value="el">
          Ελληνικά
        </option>
      </select>
    </label>
  </div>
  <label>
    {t('Invoice footer', 'Fußzeile', 'Υποσέλιδο')}<textarea bind:value={p.footer} maxlength="260"
    ></textarea>
  </label>
  <h3>{t('VAT in Germany', 'Umsatzsteuer in Deutschland', 'ΦΠΑ στη Γερμανία')}</h3>
  <div class="grid2">
    <label>
      {t('Tax treatment', 'Besteuerung', 'Φορολογικό καθεστώς')}<select bind:value={p.tax}>
        <option value="">
          {t('Choose before invoicing', 'Vor erster Rechnung wählen', 'Επιλέξτε πριν την έκδοση')}
        </option>{#each options as o}<option value={o[0]}>{o[1]}</option>{/each}
      </select>
    </label>
    <Cash
      label={t('Standard rate', 'Steuersatz', 'Συντελεστής')}
      unit="%"
      minimum={0.01}
      bind:amount={p.vat}
    />
    <label>
      {t('Change from (optional)', 'Wechsel ab (optional)', 'Μεταβολή από')}<input
        type="date"
        bind:value={p.change}
      />
    </label>
    <label>
      {t('New tax treatment', 'Neue Besteuerung', 'Νέο καθεστώς')}<select
        bind:value={p.next_tax}
        disabled={!p.change}
      >
        {#each options as o}<option value={o[0]}>{o[1]}</option>{/each}
      </select>
    </label>
  </div>
  <p>
    {t(
      'Confirm the status and start date with your tax adviser. Changing a setting leaves past sessions and issued invoices intact.',
      'Status und Datum steuerlich prüfen lassen. Frühere Sitzungen und ausgestellte Rechnungen bleiben bestehen.',
      'Επιβεβαιώστε τις ρυθμίσεις με τον λογιστή σας. Οι προηγούμενες συνεδρίες και τα τιμολόγια διατηρούνται.',
    )}
  </p>
  <details open={p.tax === 'small'}>
    <summary>
      {t('Small business thresholds', 'Kleinunternehmergrenzen', 'Όρια μικρών επιχειρήσεων')}
    </summary>
    <div class="grid2">
      <label>
        {t('Business start', 'Gründungsdatum', 'Έναρξη δραστηριότητας')}<input
          type="date"
          bind:value={p.started}
        />
      </label>
      <label>
        {t('Tracking year', 'Kalenderjahr', 'Έτος')}<input
          type="number"
          min="2000"
          max="2200"
          bind:value={p.rule_year}
          required
        />
      </label>
      <Cash
        label={t('Prior year qualifying receipts', 'Vorjahresumsatz', 'Έσοδα προηγούμενου έτους')}
        bind:amount={p.previous}
        required={false}
      />
      <Cash
        label={t('Opening receipts this year', 'Bisherige Einnahmen', 'Ήδη εισπραχθέντα ποσά')}
        bind:amount={p.opening}
        required={false}
      />
      <label>
        {t('Already counted through', 'Erfasst bis einschließlich', 'Ήδη μετρημένα έως')}<input
          type="date"
          bind:value={p.cutoff}
        />
      </label>
      <label>
        {t('Warn at (%)', 'Warnung ab (%)', 'Προειδοποίηση (%)')}<input
          type="number"
          bind:value={p.warning}
          min="1"
          max="100"
          required
        />
      </label>
    </div>
    <small>
      {t(
        'The tracker adds receipts after the cutoff date. Opening receipts stay out of payment reports.',
        'Nach dem Stichtag werden Zahlungen dazugezählt. Anfangswerte gehören nur zur Grenzwertprüfung.',
        'Προσμετρώνται οι πληρωμές μετά την ημερομηνία. Τα αρχικά ποσά δεν μπαίνουν στις αναφορές.',
      )}
    </small>
    <div class="grid2">
      <Cash
        label={t('Start year limit', 'Gründungsjahr', 'Όριο πρώτου έτους')}
        bind:amount={p.first_limit}
      />
      <Cash
        label={t('Prior year limit', 'Vorjahr', 'Όριο προηγούμενου έτους')}
        bind:amount={p.prior_limit}
      />
      <Cash
        label={t('Current year limit', 'Laufendes Jahr', 'Όριο τρέχοντος έτους')}
        bind:amount={p.current_limit}
      />
      <label>{t('Source / reference', 'Quelle', 'Πηγή')}<input bind:value={p.rule_note} /></label>
    </div>
  </details>
  <div class="actions">
    <button class="primary" disabled={ui.busy}>{t('Save settings', 'Speichern', 'Αποθήκευση')}</button>
  </div>
</form>
