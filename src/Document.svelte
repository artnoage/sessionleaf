<script lang="ts">
  import { Download, Printer, FileText } from '@lucide/svelte';
  import { ui, fmt, money, t, send } from './lib/desk.svelte';
  import { type Bill } from './lib/types';
  let editing = $derived(ui.modal === 'invoice');
  let f = $derived(ui.form);
  let preview = $state<Bill | null>(null);
  let doc = $derived<Bill | null>(editing ? preview : f);
  let problem = $state('');
  let confirmed = $state(false);
  let needsReview = $derived(preview?.review_tax && !confirmed);
  let selected = $derived(editing && f.client ? ui.eligible(f.client) : []);
  let ready = $derived(
    ui.practice.name && ui.practice.tax_id && ui.practice.address && ui.practice.tax,
  );
  $effect(() => {
    let active = true;
    if (editing) {
      preview = null;
      problem = '';
      confirmed = false;
      if (f.ids.length) {
        send<Bill>({ kind: 'preview', ids: f.ids, language: f.language })
          .then((b) => {
            if (active) preview = b;
          })
          .catch((e) => {
            if (active) problem = ui.message(e);
          });
      }
    }
    return () => {
      active = false;
    };
  });
  async function issue(open: boolean) {
    if (!preview) return;
    const saved = await ui.commit(
      { kind: 'issue', ...f, preview, confirmed },
      t('Invoice issued and archived', 'Rechnung archiviert', 'Το τιμολόγιο εκδόθηκε'),
    );
    if (saved) {
      ui.show(
        'bill',
        saved.book.invoices.find((b) => b.id === saved.result),
      );
      await ui.pdf(saved.result, false, open);
    }
  }
</script>

<div class="stack">
  {#if editing}
    <div class="grid2">
      <label>
        {t('Client', 'Name', 'Πελάτης')}<select
          bind:value={f.client}
          onchange={(e) => (f.ids = ui.eligible(e.currentTarget.value).map((v) => v.id))}
        >
          <option value="">{t('Select a client', 'Person wählen', 'Επιλέξτε πελάτη')}</option>
          {#each ui.book.clients as c}<option value={c.id}>{c.name} · {ui.code(c)}</option>{/each}
        </select>
      </label>
      <label>
        {t('Language', 'Sprache', 'Γλώσσα')}<select bind:value={f.language}>
          <option value="de">Deutsch</option><option value="en">English</option><option value="el">
            Ελληνικά
          </option>
        </select>
      </label>
    </div>
    {#if f.client}
      {#if selected.length}
        <div class="choiceList">
          {#each selected as v}
            <label class="inline">
              <input type="checkbox" value={v.id} bind:group={f.ids} />{fmt(v.date)} · {v.service}<small>
                {!ui.due(v) ? t('Paid', 'Bezahlt', 'Εξοφλήθηκε') : ''}
              </small><strong class="push">{money(v.gross)}</strong>
            </label>
          {/each}
        </div>
      {:else}<p>
          {t(
            'No uninvoiced visits for this client.',
            'Keine weiteren abrechenbaren Sitzungen.',
            'Δεν υπάρχουν συνεδρίες προς τιμολόγηση.',
          )}
        </p>{/if}
    {/if}
    {#if !ready}<button class="outline" onclick={() => ui.show('settings', ui.practice)}>
        {t('Set up invoicing', 'Rechnungen einrichten', 'Ρυθμίσεις τιμολόγησης')}
      </button>
    {:else if f.client && (!ui.client(f.client).address || !ui.client(f.client).domestic)}<button
        class="outline"
        onclick={() => ui.edit(ui.client(f.client))}
      >
        {t('Edit billing details', 'Rechnungsanschrift bearbeiten', 'Στοιχεία χρέωσης')}
      </button>{/if}
    {#if problem}<div class="alert" role="alert">{problem}</div>
      {#if ready && f.client && ui.client(f.client).address && ui.client(f.client).domestic}<button
          class="outline"
          onclick={() => ui.show('settings', ui.practice)}
        >
          {t('Review VAT settings', 'Umsatzsteuer prüfen', 'Έλεγχος ΦΠΑ')}
        </button>{/if}
    {/if}
  {/if}
  {#if doc}
    <section class="sheet stack">
      <div class="spread">
        <h2>
          {doc.language === 'de' ? 'Rechnung' : doc.language === 'el' ? 'Τιμολόγιο' : 'Invoice'} · {doc.number}
        </h2>
        <span>{fmt(doc.issued)}</span>
      </div>
      <div class="grid2">
        <div>
          <strong>{doc.issuer}</strong>
          <p>{doc.from_address}</p>
          <small>{doc.tax_id} · {doc.email}</small>
        </div>
        <div>
          <strong>{doc.recipient}</strong>
          <p>{doc.address}</p>
        </div>
      </div>
      <div>
        {#each doc.lines as line}
          <div class="spread line">
            <span>
              {fmt(line.date)} · {line.service} · {line.minutes} min {line.kind !== 'completed'
                ? '· ' + ui.label(line.kind)
                : ''}<small>
                {line.tax === 'vat'
                  ? line.rate / 100 + '% VAT'
                  : line.tax === 'small'
                    ? '§19 UStG'
                    : '§4 Nr. 14a UStG'}
              </small>
            </span><strong>{money(line.gross)}</strong>
          </div>
        {/each}
      </div>
      <div class="stack compact">
        {#if doc.vat}<div class="spread">
            {t('VAT included', 'Enthaltene USt.', 'ΦΠΑ')}<span>{money(doc.vat)}</span>
          </div>{/if}
        <div class="spread">{t('Total', 'Gesamt', 'Σύνολο')}<strong>{money(doc.gross)}</strong></div>
        <div class="spread">
          {t('Paid at issue', 'Bei Ausstellung bezahlt', 'Πληρωμή κατά την έκδοση')}<span>
            {money(doc.paid)}
          </span>
        </div>
        <div class="spread">
          <strong>
            {doc.gross === doc.paid
              ? t('Paid in full', 'Vollständig bezahlt', 'Εξοφλήθηκε')
              : t('Due', 'Zahlbar bis', 'Έως') + ' · ' + fmt(doc.due)}
          </strong><strong>
            {money(doc.gross - doc.paid)}
          </strong>
        </div>
      </div>
      {#if doc.iban}<small>IBAN · {doc.iban}</small>{/if}
      {#if doc.footer}<p>{doc.footer}</p>{/if}
    </section>
    {#if !editing}
      {#if doc.cancelled}<div class="spread">
          <span>{ui.label('cancelled')} · {fmt(doc.cancelled)}</span><button
            class="outline"
            onclick={() => ui.pdf(doc!.id, true)}
          >
            <Download />{doc.correction}
          </button>
        </div>
      {:else}
        <div class="spread">
          <span>
            {t('Balance now', 'Aktuell offen', 'Υπόλοιπο τώρα')} ·
            <strong>{money(ui.owed(doc))}</strong>
          </span>
          {#if ui.owed(doc) && ui.editable}<button
              onclick={() =>
                ui.pay(
                  ui.client(doc!.client),
                  doc!.lines.filter((v) => ui.due(v)).map((v) => v.id),
                )}
            >
              {t('Record payment', 'Zahlung erfassen', 'Πληρωμή')}
            </button>{/if}
        </div>
      {/if}
    {/if}
    <small>
      {t(
        'Open the saved PDF in your usual viewer to print. Exported files are unencrypted.',
        'Zum Drucken die gespeicherte PDF öffnen. Exportierte Dateien sind unverschlüsselt.',
        'Για εκτύπωση ανοίξτε το PDF. Τα εξαγόμενα αρχεία δεν είναι κρυπτογραφημένα.',
      )}
    </small>
    {#if editing && doc.review_tax}
      <div class="soft stack">
        <p>
          {t(
            'Check each service date and VAT amount. Issuing will apply the tax treatment shown above and keep the total fee and payments unchanged.',
            'Leistungsdaten und Steuerbeträge prüfen. Beim Ausstellen wird die angezeigte Besteuerung übernommen. Gesamthonorar und Zahlungen bleiben gleich.',
            'Ελέγξτε τις ημερομηνίες και τον ΦΠΑ. Κατά την έκδοση θα εφαρμοστεί η παραπάνω φορολόγηση χωρίς αλλαγή της συνολικής χρέωσης και των πληρωμών.',
          )}
        </p>
        <label class="inline">
          <input type="checkbox" bind:checked={confirmed} />{t(
            'I have confirmed the VAT treatment.',
            'Besteuerung geprüft und bestätigt.',
            'Επιβεβαίωσα το καθεστώς ΦΠΑ.',
          )}
        </label>
      </div>
    {/if}
    <div class="actions wrap">
      {#if editing}
        <button class="outline" disabled={ui.busy || needsReview} onclick={() => issue(true)}>
          <Printer />{t('Issue & open for print', 'Ausstellen & öffnen', 'Έκδοση και άνοιγμα')}
        </button>
        <button class="primary" disabled={ui.busy || needsReview} onclick={() => issue(false)}>
          <FileText />{t('Issue & save PDF', 'Ausstellen & speichern', 'Έκδοση και αποθήκευση')}
        </button>
      {:else}
        {#if !doc.cancelled && ui.editable}<button
            class="plain danger"
            onclick={() => ui.show('cancel', doc)}
          >
            {t('Cancel invoice', 'Stornieren', 'Ακύρωση τιμολογίου')}
          </button>{/if}
        <button class="outline" onclick={() => ui.pdf(doc!.id, false, true)}>
          <Printer />{t('Open for print', 'Drucken', 'Εκτύπωση')}
        </button>
        <button class="primary" onclick={() => ui.pdf(doc!.id)}>
          <Download />{t('Save PDF', 'PDF speichern', 'Λήψη PDF')}
        </button>
      {/if}
    </div>
  {/if}
</div>
