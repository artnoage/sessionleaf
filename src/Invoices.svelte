<script lang="ts">
  import { Files, Plus, Search, Download } from '@lucide/svelte';
  import { ui, t, money, fmt } from './lib/desk.svelte';
  import { match, type Bill } from './lib/types';
  let mode = $state('');
  let labels: Record<string, string> = {
    unpaid: t('Unpaid', 'Offen', 'Εκκρεμεί'),
    partial: t('Partly paid', 'Teilbezahlt', 'Μερική πληρωμή'),
    paid: t('Paid', 'Bezahlt', 'Εξοφλήθηκε'),
    cancelled: ui.label('cancelled'),
  };
  const status = (b: Bill) =>
    b.cancelled ? 'cancelled' : !ui.owed(b) ? 'paid' : ui.owed(b) < b.gross ? 'partial' : 'unpaid';
  let items = $derived(
    ui.book.invoices
      .filter(
        (b) =>
          match([b.number, b.correction, b.recipient, ui.client(b.client).name].join(' '), ui.search) &&
          (!mode || mode === status(b)),
      )
      .reverse(),
  );
</script>

<header class="pageHeading">
  <div>
    <div class="eyebrow">{t('Document archive', 'Dokumentenarchiv', 'Αρχείο εγγράφων')}</div>
    <h1>{t('Invoices', 'Rechnungen', 'Τιμολόγια')}</h1>
  </div>
  <button class="primary" disabled={!ui.editable} onclick={() => ui.invoice()}>
    <Plus />{t('New invoice', 'Neue Rechnung', 'Νέο τιμολόγιο')}
  </button>
</header>
<div class="toolbar">
  <div class="search">
    <Search /><input
      placeholder={t('Client or invoice number…', 'Name oder Nummer…', 'Πελάτης ή αριθμός…')}
      bind:value={ui.search}
    />
  </div>
  <select bind:value={mode} aria-label="Status">
    <option value="">
      {t('All statuses', 'Alle Status', 'Κατάσταση')}
    </option>{#each Object.entries(labels) as [key, label]}<option value={key}>{label}</option>{/each}
  </select>
</div>
{#if items.length}
  <div class="tablewrap">
    <table>
      <thead>
        <tr>
          <th>{t('Number', 'Nummer', 'Αριθμός')}</th><th>
            {t('Recipient', 'Empfänger', 'Παραλήπτης')}
          </th><th>{t('Issued', 'Datum', 'Έκδοση')}</th><th>{t('Status', 'Status', 'Κατάσταση')}</th><th
            class="amount"
          >
            {t('Total', 'Betrag', 'Σύνολο')}
          </th><th>PDF</th>
        </tr>
      </thead>
      <tbody>
        {#each items as b (b.id)}
          <tr>
            <td>
              <button class="plain" onclick={() => ui.show('bill', b)}>
                {b.number}
              </button>{#if b.cancelled}<small>{b.correction}</small>{/if}
            </td>
            <td>
              <button class="person" onclick={() => ui.show('bill', b)}>{b.recipient}</button>
            </td><td>{fmt(b.issued)}</td>
            <td>
              <span class={['pill', { paid: status(b) === 'paid', warm: !b.cancelled && ui.owed(b) }]}>
                {labels[status(b)]}
              </span>
            </td>
            <td class="amount"><strong>{money(b.gross)}</strong></td>
            <td>
              <button class="icon" aria-label="Save PDF" onclick={() => ui.pdf(b.id)}>
                <Download />
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else}<div class="empty">
    <Files />
    <h2>{t('No invoices here yet', 'Noch keine Rechnungen', 'Κανένα τιμολόγιο')}</h2>
    <p>
      {t(
        'Select recorded sessions to prepare an invoice.',
        'Erstelle eine Rechnung aus den erfassten Sitzungen.',
        'Επιλέξτε συνεδρίες για να δημιουργήσετε τιμολόγιο.',
      )}
    </p>
  </div>{/if}
