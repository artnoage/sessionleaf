<script lang="ts">
  import { onMount } from 'svelte';
  import { X, Download, Paperclip } from '@lucide/svelte';
  import { ui, fmt, money, t } from './lib/desk.svelte';
  import { clone, categories, byDate } from './lib/types';
  import { periodTotals } from './lib/report';
  import ClientEditor from './ClientEditor.svelte';
  import VisitEditor from './VisitEditor.svelte';
  import Profile from './Profile.svelte';
  import Document from './Document.svelte';
  import Billing from './Billing.svelte';
  import Rate from './Rate.svelte';
  import Cash from './Cash.svelte';
  import Import from './Import.svelte';
  let modal: HTMLDialogElement;
  let name = $derived(ui.modal);
  let f = $derived(ui.form);
  let password = $state('');
  let written = $state(false);
  const titles: Record<string, string> = {
    recovery: t('Keep your recovery key', 'Schlüssel sicher aufbewahren', 'Κλειδί ανάκτησης'),
    settings: t('Practice & invoices', 'Praxis & Rechnungen', 'Γραφείο και τιμολόγια'),
    rate: t('Service & fee', 'Leistung & Preis', 'Υπηρεσία και τιμή'),
    invoice: t('Preview invoice', 'Rechnungsvorschau', 'Προεπισκόπηση τιμολογίου'),
    bill: t('Issued invoice', 'Ausgestellte Rechnung', 'Τιμολόγιο'),
    payment: t('Record payment', 'Zahlung erfassen', 'Καταχώριση πληρωμής'),
    detail: t('Session details', 'Sitzungsdetails', 'Στοιχεία συνεδρίας'),
    reverse: t('Reverse payment?', 'Zahlung stornieren?', 'Αντιλογισμός πληρωμής;'),
    cancel: t('Cancel invoice?', 'Rechnung stornieren?', 'Ακύρωση τιμολογίου;'),
    expense: t('Expense', 'Ausgabe', 'Δαπάνη'),
    import: t('Import clients', 'Kontakte importieren', 'Εισαγωγή πελατών'),
    export: t('Export', 'Export', 'Εξαγωγή'),
    move: t('Move practice', 'Praxis übertragen', 'Μεταφορά γραφείου'),
    resume: t('Resume editing here?', 'Hier fortsetzen?', 'Συνέχεια εδώ;'),
    restore: t('Restore a backup', 'Sicherung öffnen', 'Επαναφορά αντιγράφου'),
    void: t('Remove this session?', 'Sitzung entfernen?', 'Αφαίρεση συνεδρίας;'),
    goal: t('Monthly goal', 'Monatsziel', 'Μηνιαίος στόχος'),
  };
  const title = $derived(
    name === 'profile'
      ? f.name
      : name === 'editClient'
        ? f.client.id
          ? t('Edit client', 'Bearbeiten', 'Επεξεργασία')
          : t('New client', 'Neue Person', 'Νέος πελάτης')
        : name === 'session'
          ? f.id
            ? t('Edit session', 'Sitzung bearbeiten', 'Αλλαγή συνεδρίας')
            : t('Record session', 'Sitzung erfassen', 'Νέα συνεδρία')
          : titles[name],
  );
  const saved = t('Saved', 'Gespeichert', 'Αποθηκεύτηκε');
  onMount(() => {
    modal.showModal();
    return () => modal?.close();
  });
  async function confirm() {
    if (name === 'move' || name === 'resume' || name === 'restore') {
      const result = await ui.update({ kind: name, password });
      if (result) {
        ui.nav('today');
        ui.modal = '';
        ui.form = {};
        ui.flash(saved);
      }
    } else if (name === 'reverse') {
      await ui.reverse(f.id, true);
    } else {
      await ui.commit({ kind: name, id: f.id }, saved);
    }
  }
  function saveRate(e: SubmitEvent) {
    e.preventDefault();
    const p = clone(ui.practice);
    if (f.index === -1) p.services.push(f.value);
    else p.services[f.index] = f.value;
    ui.commit({ kind: 'settings', data: p }, saved);
  }
  async function exportData(format: string) {
    const cmd = { kind: 'export', what: f.what, period: f.period, format, language: ui.lang };
    if (format === 'pdf') {
      const { items, ...totals } = periodTotals(ui.book, f.period);
      if (await ui.raw({ ...cmd, totals }, saved)) await ui.close();
    } else if (await ui.raw(cmd, saved)) await ui.close();
  }
</script>

<dialog
  bind:this={modal}
  class={[
    'modal',
    { large: name === 'profile', medium: ['invoice', 'bill', 'settings', 'editClient'].includes(name) },
  ]}
  aria-labelledby="modal-heading"
  oncancel={(e) => {
    e.preventDefault();
    if (!ui.busy && name !== 'recovery') ui.close();
  }}
>
  <div class="modalHeader">
    <h2 id="modal-heading">{title}</h2>
    {#if name !== 'recovery'}<button
        disabled={ui.busy}
        class="icon"
        aria-label="Close"
        onclick={() => ui.close()}
      >
        <X />
      </button>{/if}
  </div>
  <div class="modalBody">
    {#if name === 'recovery'}
      <div class="stack">
        <p>
          {t(
            'Store this key separately from the computer. It opens your encrypted records if you forget the password. It will only appear once.',
            'Separat aufbewahren. Mit diesem Schlüssel kannst du ein vergessenes Passwort ersetzen. Er wird nur einmal angezeigt.',
            'Φυλάξτε το κλειδί χωριστά. Ανοίγει τα αρχεία σε περίπτωση απώλειας κωδικού. Εμφανίζεται μόνο μία φορά.',
          )}
        </p>
        <code class="soft key">{f.key.match(/.{1,8}/g).join(' ')}</code>
        <label class="inline">
          <input type="checkbox" bind:checked={written} />{t(
            'I saved the key somewhere safe',
            'Ich habe den Schlüssel sicher aufbewahrt',
            'Αποθήκευσα το κλειδί σε ασφαλές μέρος',
          )}
        </label>
        <div class="actions">
          <button
            disabled={!written}
            class="primary"
            onclick={async () => {
              await ui.close();
              ui.show('rate', {
                index: -1,
                value: {
                  name: '',
                  fee: 0,
                  minutes: 50,
                  location: '',
                  net: false,
                  exempt: false,
                  effective: '',
                },
              });
            }}
          >
            {t('Continue', 'Weiter', 'Συνέχεια')}
          </button>
        </div>
      </div>
    {:else if name === 'profile'}<Profile />
    {:else if name === 'detail'}
      <div class="stack">
        <div class="spread">
          <h3>{ui.client(f.client).name}</h3>
          {fmt(f.date)}
        </div>
        <div class="soft stack">
          <strong>{f.service} · {f.minutes} min · {f.location}</strong>
          <div class="spread">{ui.label(f.kind)}<strong>{money(f.gross)}</strong></div>
          <div class="spread">{t('Due', 'Offen', 'Υπόλοιπο')}<strong>{money(ui.due(f))}</strong></div>
        </div>
        {#each ui.book.allocations.filter((a) => a.visit === f.id) as a}
          {const payment = $derived(ui.book.payments.find((p) => p.id === a.payment)!)}
          <div class="spread line">
            <span>{fmt(payment.date)} · {ui.label(payment.method)} · {money(a.amount)}</span>
            {#if payment.reversed}<small>{t('Reversed', 'Storniert', 'Αντιλογίστηκε')}</small>
            {:else}<button
                class="plain"
                disabled={!ui.editable}
                onclick={() => ui.show('reverse', payment)}
              >
                {t('Reverse', 'Stornieren', 'Αντιλογισμός')}
              </button>{/if}
          </div>
        {/each}
        <div class="row wrap">
          {#if !ui.invoiceFor(f.id) && ui.due(f) === f.gross && ui.editable}
            <button class="plain danger" onclick={() => ui.show('void', f)}>
              {t('Remove', 'Entfernen', 'Αφαίρεση')}
            </button>
            <button class="outline" onclick={() => ui.session(ui.client(f.client), f)}>
              {t('Edit', 'Bearbeiten', 'Αλλαγή')}
            </button>
          {/if}
          {#if ui.due(f) && ui.editable}<button
              class="primary push"
              onclick={() => ui.pay(ui.client(f.client), [f.id])}
            >
              {t('Payment details', 'Zahlung erfassen', 'Καταχώριση πληρωμής')}
            </button>{/if}
        </div>
      </div>
    {:else if name === 'session' || name === 'payment'}<VisitEditor />
    {:else if name === 'invoice' || name === 'bill'}<Document />
    {:else if name === 'settings'}<Billing />
    {:else if name === 'editClient'}<ClientEditor />
    {:else if name === 'import'}<Import />
    {:else if name === 'export'}
      <div class="stack">
        <p>
          {f.what === 'clients'
            ? t(
                'Includes client identities and billing details. Store this file securely.',
                'Enthält personenbezogene Daten. Bitte geschützt ablegen.',
                'Περιέχει προσωπικά στοιχεία. Φυλάξτε το αρχείο με ασφάλεια.',
              )
            : t(
                'Financial transactions without client names, contact details or service descriptions.',
                'Finanzdaten ohne Namen, Kontaktdaten oder Leistungsbeschreibungen.',
                'Συναλλαγές χωρίς ονόματα, στοιχεία επικοινωνίας ή περιγραφές υπηρεσιών.',
              )}
        </p>
        <small>
          {t(
            'Exported files are unencrypted.',
            'Exporte sind unverschlüsselt.',
            'Η εξαγωγή δεν είναι κρυπτογραφημένη.',
          )}
        </small>
        <div class="actions wrap">
          {#if f.what === 'report'}<button class="outline" onclick={() => exportData('pdf')}>
              <Download />{t('PDF summary', 'PDF-Übersicht', 'Σύνοψη PDF')}
            </button>{/if}
          <button class="outline" onclick={() => exportData('csv')}><Download />CSV</button><button
            class="primary"
            onclick={() => exportData('xlsx')}
          >
            <Download />Excel
          </button>
        </div>
      </div>
    {:else if name === 'rate'}
      <form class="stack" onsubmit={saveRate}>
        <Rate bind:value={f.value} catalog={false} />
        {#if !ui.practice.services.length && !ui.space?.demo}
          <div class="soft stack">
            <p>
              {t(
                'Backups are encrypted. To keep a copy off this computer, choose an external drive or an approved OneDrive folder. You can also do this later in Settings.',
                'Sicherungen werden verschlüsselt. Wähle ein externes Laufwerk oder einen geeigneten OneDrive-Ordner für eine zweite Kopie. Auch später in den Einstellungen möglich.',
                'Τα αντίγραφα είναι κρυπτογραφημένα. Για δεύτερο αντίγραφο επιλέξτε εξωτερικό δίσκο ή εγκεκριμένο φάκελο OneDrive. Μπορείτε να το κάνετε αργότερα στις ρυθμίσεις.',
              )}
            </p>
            <button
              type="button"
              class="outline"
              disabled={ui.busy}
              onclick={() => ui.update({ kind: 'folder' })}
            >
              {t('Choose backup folder', 'Sicherungsziel wählen', 'Επιλογή φακέλου')}
            </button>
            <small class="path">
              {ui.space?.warning ? ui.message(ui.space.warning) : ui.space?.folder}
            </small>
          </div>
        {/if}
        <div class="actions">
          {#if !ui.practice.services.length}<button
              type="button"
              class="plain"
              onclick={() => ui.close()}
            >
              {t('Skip for now', 'Später', 'Αργότερα')}
            </button>{/if}<button disabled={ui.busy} class="primary">
            {t('Save service', 'Speichern', 'Αποθήκευση')}
          </button>
        </div>
      </form>
    {:else if name === 'goal'}
      <form
        class="stack"
        onsubmit={(e) => {
          e.preventDefault();
          ui.commit({ kind: 'settings', data: { ...ui.practice, goal: f.goal } }, saved);
        }}
      >
        <Cash label={title} bind:amount={f.goal} required={false} /><button class="primary">
          {t('Save', 'Speichern', 'Αποθήκευση')}
        </button>
      </form>
    {:else if name === 'expense'}
      <form
        class="stack"
        onsubmit={(e) => {
          e.preventDefault();
          ui.commit({ kind: 'expense', data: f }, saved);
        }}
      >
        <label>
          {t('Description', 'Beschreibung', 'Περιγραφή')}<input bind:value={f.title} required />
        </label>
        <div class="grid2">
          <Cash label={t('Amount', 'Betrag', 'Ποσό')} bind:amount={f.amount} minimum={0.01} />
          <label>
            {t('Date', 'Datum', 'Ημερομηνία')}<input type="date" required bind:value={f.date} />
          </label>
        </div>
        <label>
          {t('Category', 'Kategorie', 'Κατηγορία')}<select bind:value={f.category}>
            {#each categories as c}<option value={c}>{ui.label(c)}</option>{/each}
          </select>
        </label>
        <label class="inline">
          <input type="checkbox" bind:checked={f.paid} />{t('Paid', 'Bezahlt', 'Πληρώθηκε')}
        </label>
        {#if !f.series}<label class="inline">
            <input type="checkbox" bind:checked={f.repeat} />{t(
              'Repeat monthly',
              'Monatlich wiederholen',
              'Μηνιαία επανάληψη',
            )}
          </label>{/if}
        <div class="actions">
          {#if f.id}<button
              class="outline"
              type="button"
              onclick={async () => {
                if (f.attachment) await ui.raw({ kind: 'receipt', id: f.id }, saved);
                else {
                  const r = await ui.update({ kind: 'attach', id: f.id });
                  if (r) f.attachment = r.book.expenses.find((e) => e.id === f.id)?.attachment;
                }
              }}
            >
              <Paperclip />{f.attachment
                ? t('Save copy', 'Beleg speichern', 'Λήψη')
                : t('Attach receipt', 'Beleg hinzufügen', 'Επισύναψη')}
            </button>{/if}
          <button class="primary" disabled={!ui.editable || ui.busy}>
            {t('Save expense', 'Speichern', 'Αποθήκευση')}
          </button>
        </div>
      </form>
    {:else}
      <div class="stack">
        {#if name === 'cancel'}<p>{f.number} · {money(f.gross)}</p>
          <p>
            {t(
              'Keep the original, issue a linked cancellation and make the sessions available to invoice again. Payments stay unchanged.',
              'Das Original bleibt erhalten. Eine Stornorechnung wird erstellt. Zahlungen bleiben bestehen.',
              'Το πρωτότυπο διατηρείται. Εκδίδεται ακυρωτικό χωρίς αλλαγή των πληρωμών.',
            )}
          </p>
        {:else if name === 'reverse'}<p>{money(f.amount)} · {fmt(f.date)}</p>
          <p>
            {t(
              'This reverses the entire payment, including any other visits it covered.',
              'Die gesamte Zahlung für alle zugehörigen Sitzungen wird rückgängig gemacht.',
              'Αντιλογίζεται ολόκληρη η πληρωμή για όλες τις συνεδρίες που κάλυψε.',
            )}
          </p>
        {:else if name === 'void'}<p>{fmt(f.date)} · {f.service} · {money(f.gross)}</p>
        {:else if name === 'restore'}
          <p>
            {t(
              'The restored copy will become active. A local copy of this practice will be retained. Verify invoice numbering before you continue.',
              'Die Sicherung wird aktiv. Die bisherige Praxis bleibt lokal erhalten. Rechnungsnummern prüfen.',
              'Το αντίγραφο θα ενεργοποιηθεί. Το προηγούμενο θα διατηρηθεί τοπικά. Ελέγξτε την αρίθμηση.',
            )}
          </p>
          <label>
            {t('Backup password', 'Passwort der Sicherung', 'Κωδικός αντιγράφου')}<input
              type="password"
              bind:value={password}
            />
          </label>
        {:else if name === 'move'}<p>
            {t(
              'Save an encrypted transfer file. This computer will become read-only. On the other computer choose Restore from a backup.',
              'Speichere die verschlüsselte Kopie. Dieser Computer bleibt danach schreibgeschützt. Öffne die Sicherung auf dem anderen Gerät.',
              'Αποθηκεύστε το αρχείο μεταφοράς. Εδώ θα επιτρέπεται μόνο ανάγνωση. Επιλέξτε επαναφορά στον άλλο υπολογιστή.',
            )}
          </p>
        {:else if name === 'resume'}<p>
            {t(
              'Only resume if no other computer is editing this practice. Changes made elsewhere cannot be merged.',
              'Nur fortfahren, wenn keine andere Kopie bearbeitet wird. Änderungen werden nicht zusammengeführt.',
              'Συνεχίστε μόνο αν δεν χρησιμοποιείτε άλλο αντίγραφο. Δεν γίνεται συγχώνευση αλλαγών.',
            )}
          </p>{/if}
        <div class="actions">
          <button class="outline" onclick={() => ui.close()}>
            {t('Go back', 'Zurück', 'Πίσω')}
          </button><button class="primary" disabled={ui.busy} onclick={confirm}>
            {name === 'restore'
              ? t('Choose backup', 'Sicherung auswählen', 'Επιλογή αντιγράφου')
              : t('Confirm', 'Bestätigen', 'Επιβεβαίωση')}
          </button>
        </div>
      </div>
    {/if}
    {#if ui.error}<div class="alert" role="alert">{ui.error}</div>{/if}
  </div>
</dialog>
