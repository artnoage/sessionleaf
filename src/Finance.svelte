<script lang="ts">
  import {
    Plus,
    Download,
    ChevronLeft,
    ChevronRight,
    ArrowUpRight,
    ArrowDownLeft,
    Wallet,
    Paperclip,
    Repeat2,
  } from '@lucide/svelte';
  import { ui, money, fmt, t } from './lib/desk.svelte';
  import { today, monthly, byDate } from './lib/types';
  import { periodTotals, recurring, breakdown } from './lib/report';
  let month = $state(today().slice(0, 7)),
    annual = $state(false);
  let year = $derived(month.slice(0, 4));
  let period = $derived(annual ? year : month);
  let totals = $derived(periodTotals(ui.book, period));
  let expenses = $derived(
    [
      ...ui.book.expenses.filter((e) => e.date.startsWith(period)),
      ...(annual ? [] : recurring(ui.book, month)),
    ].sort(byDate),
  );
  let by = $state<'service' | 'source' | 'location'>('service');
  let compare = $derived(periodTotals(ui.book, String(Number(year) - 1)));
  let series = $derived(
    Array.from({ length: 12 }, (_, i) => {
      const key = year + '-' + String(i + 1).padStart(2, '0');
      return { ...periodTotals(ui.book, key), key };
    }),
  );
  let max = $derived(Math.max(100, ...series.flatMap((x) => [x.earned, x.received, x.expenses])));
  let goal = $derived(ui.practice.goal * (annual ? 12 : 1));
  function step(n: number) {
    month = monthly(month, n * (annual ? 12 : 1));
  }
</script>

<header class="pageHeading">
  <div><h1>{t('Finances', 'Finanzen', 'Οικονομικά')}</h1></div>
  <div class="row">
    <button class="outline" onclick={() => ui.show('export', { period, what: 'report' })}>
      <Download />{t('Export', 'Export', 'Εξαγωγή')}
    </button>
    <button class="primary" disabled={!ui.editable} onclick={() => ui.expense()}>
      <Plus />{t('Expense', 'Ausgabe', 'Δαπάνη')}
    </button>
  </div>
</header>
<div class="spread periods">
  <div class="switch">
    <button class={{ selected: !annual }} onclick={() => (annual = false)}>
      {t('Month', 'Monat', 'Μήνας')}
    </button><button class={{ selected: annual }} onclick={() => (annual = true)}>
      {t('Year', 'Jahr', 'Έτος')}
    </button>
  </div>
  <div class="row">
    <button aria-label="Previous" class="icon" onclick={() => step(-1)}><ChevronLeft /></button><strong>
      {annual ? year : fmt(month + '-01', { month: 'long', year: 'numeric' })}
    </strong><button class="icon" aria-label="Next" onclick={() => step(1)}><ChevronRight /></button>
  </div>
</div>
<section class="summary">
  <div>
    <span><ArrowUpRight />{t('Fees earned', 'Honorare', 'Αμοιβές')}</span><strong>
      {money(totals.earned)}
    </strong>
  </div>
  <div>
    <span><ArrowDownLeft />{t('Received', 'Eingänge', 'Εισπράξεις')}</span><strong>
      {money(totals.received)}
    </strong>
  </div>
  <div>
    <span><Wallet />{t('Net cash flow', 'Geldfluss', 'Ταμειακή ροή')}</span><strong>
      {money(totals.cash)}
    </strong>
  </div>
</section>
{#if annual}
  <section class="card stack">
    <div class="spread">
      <h2>{t('Year in review', 'Jahresübersicht', 'Ετήσια επισκόπηση')}</h2>
      <small>
        {Number(year) - 1} · {t('Received', 'Einnahmen', 'Εισπράξεις')}
        {money(compare.received)}
      </small>
    </div>
    <div class="chart">
      {#each series as m}
        <button
          title={fmt(m.key + '-01', { month: 'long' }) +
            ' · ' +
            money(m.received) +
            ' / ' +
            money(m.expenses)}
          onclick={() => {
            month = m.key;
            annual = false;
          }}
        >
          <div>
            <i style:height={(m.received / max) * 100 + '%'}></i><i
              style:height={(m.expenses / max) * 100 + '%'}
            ></i>
          </div>
          {fmt(m.key + '-01', { month: 'short' })}
        </button>
      {/each}
    </div>
    <div class="row muted legend">
      <span></span>{t('Received', 'Eingänge', 'Εισπράξεις')}<span></span>{t(
        'Cash outflows',
        'Ausgaben',
        'Εκροές',
      )}
    </div>
  </section>
{/if}
<div class="grid2 blockGap">
  <div class="card stack">
    <h3>{t('Practice overview', 'Überblick', 'Σύνοψη')}</h3>
    {#each [[t('Completed sessions', 'Durchgeführt', 'Συνεδρίες'), totals.sessions], [t('Average fee', 'Ø Honorar', 'Μέση αμοιβή'), money(totals.average)], [t('Cancellations / no-shows', 'Absagen / Ausfälle', 'Ακυρώσεις / απουσίες'), totals.cancelled], [t('Unpaid at period end', 'Offen zum Periodenende', 'Ανεξόφλητα'), money(totals.outstanding)], [t('VAT on fees', 'USt. auf Honorare', 'ΦΠΑ αμοιβών'), money(totals.vat)]] as row}
      <div class="spread"><span class="muted">{row[0]}</span><strong>{row[1]}</strong></div>
    {/each}
  </div>
  <div class="card stack">
    <h3>{t('Cash movement', 'Zahlungsfluss', 'Ταμειακές κινήσεις')}</h3>
    <div class="spread">
      <span class="muted">
        {t('Business expenses', 'Betriebsausgaben', 'Επαγγελματικές δαπάνες')}
      </span><strong>{money(totals.business)}</strong>
    </div>
    <div class="spread">
      <span class="muted">{t('Other outflows', 'Sonstige Abflüsse', 'Λοιπές εκροές')}</span><strong>
        {money(totals.expenses - totals.business)}
      </strong>
    </div>
    <div class="spread">
      <span class="muted">
        {t('Cash before personal outflows', 'Vor privaten Ausgaben', 'Πριν τα προσωπικά έξοδα')}
      </span><strong>{money(totals.received - totals.business)}</strong>
    </div>
    <button
      class="plain spread"
      onclick={() => ui.show('goal', { goal: ui.practice.goal })}
      disabled={!ui.editable}
    >
      {t('Receipts goal', 'Einnahmenziel', 'Στόχος εισπράξεων')}<strong>
        {goal ? money(goal) : '+ ' + t('Set goal', 'Ziel setzen', 'Στόχος')}
      </strong>
    </button>
    {#if goal}<progress value={Math.max(totals.received, 0)} max={goal}></progress>{/if}
  </div>
</div>
{#if totals.items.length}
  <div class="card stack">
    <div class="spread">
      <h3>{t('Earned fees by', 'Honorar nach', 'Αμοιβές ανά')}</h3>
      <select style="width:auto" aria-label="Group by" bind:value={by}>
        <option value="service">{t('Service', 'Leistung', 'Υπηρεσία')}</option><option value="location">
          {t('Location', 'Ort', 'Τοποθεσία')}
        </option><option value="source">{t('Client source', 'Quelle', 'Προέλευση')}</option>
      </select>
    </div>
    {#each breakdown(totals.items, by) as [key, value]}
      <div class="spread">
        <span>{ui.label(key)}</span><progress style="width:40%" max={totals.earned || 1} {value}
        ></progress><strong>{money(value)}</strong>
      </div>
    {/each}
  </div>
{/if}
<div class="sectionTitle">
  <h2>{t('Expenses', 'Ausgaben', 'Δαπάνες')}</h2>
  <span class="muted">{money(totals.expenses)}</span>
</div>
{#if expenses.length}
  <div class="tablewrap">
    <table>
      <tbody>
        {#each expenses as e}
          <tr>
            <td>{fmt(e.date)}</td><td>
              <button class="plain" onclick={() => ui.expense(e)}>
                {e.title}
                {#if e.repeat || e.series}<Repeat2 />{/if}{#if e.attachment}<Paperclip />{/if}
              </button>
            </td>
            <td>{ui.label(e.category)}</td><td class="amount">{money(e.amount)}</td>
            <td>
              {#if e.paid}<span class="pill paid">
                  {t('Paid', 'Bezahlt', 'Εξοφλήθηκε')}
                </span>{:else}<button
                  class="outline small"
                  disabled={!ui.editable}
                  onclick={() => ui.expense({ ...e, paid: true })}
                >
                  {t('Confirm payment', 'Bestätigen', 'Επιβεβαίωση')}
                </button>{/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else}
  <div class="empty">
    <p>
      {t('No expenses for this period.', 'Keine Ausgaben in diesem Zeitraum.', 'Δεν υπάρχουν δαπάνες.')}
    </p>
  </div>
{/if}
