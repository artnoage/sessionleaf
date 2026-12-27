<script lang="ts">
  import { Pencil, Plus } from '@lucide/svelte';
  import { ui, t, money, fmt } from './lib/desk.svelte';
  import { byDate, type Client, rate, today } from './lib/types';
  import VisitList from './VisitList.svelte';
  let c = $derived(ui.form as Client);
  let rows = $derived(ui.visits.filter((v) => v.client === c.id).sort(byDate));
  let payments = $derived(
    ui.book.payments
      .filter((p) => p.client === c.id)
      .reverse()
      .sort(byDate),
  );
  let r = $derived(rate(c, today()));
</script>

<div class="stack">
  <div class="spread">
    <div>
      <strong>{ui.code(c)} · {ui.label(c.status)} · {ui.label(c.source)}</strong><small>
        {[c.email, c.phone].filter(Boolean).join(' · ')}
      </small>
    </div>
    <button class="outline" disabled={!ui.editable} onclick={() => ui.edit(c)}>
      <Pencil />{t('Edit client', 'Bearbeiten', 'Επεξεργασία')}
    </button>
  </div>
  <div class="grid2 soft">
    <div>
      {t('Outstanding', 'Offen', 'Οφειλή')}
      <h2>{money(ui.balance(c.id))}</h2>
    </div>
    <div>
      {t('Available credit', 'Guthaben', 'Πίστωση')}
      <h2>{money(ui.book.credits[c.id] || 0)}</h2>
    </div>
  </div>
  <div class="row wrap">
    <button class="primary" disabled={!ui.editable} onclick={() => ui.session(c)}>
      <Plus />{t('Session', 'Sitzung', 'Συνεδρία')}
    </button>
    <button class="outline" disabled={!ui.editable} onclick={() => ui.pay(c)}>
      {t('Record payment', 'Zahlung erfassen', 'Πληρωμή')}
    </button>
    <button
      class="outline"
      disabled={!ui.editable || !ui.eligible(c.id).length}
      onclick={() => ui.invoice(c.id)}
    >
      {t('Create invoice', 'Rechnung erstellen', 'Έκδοση τιμολογίου')}
    </button>
  </div>
  <details>
    <summary>
      {t('Usual rate and history', 'Preise und Verlauf', 'Τιμή και ιστορικό')} · {r.name}
      {r.fee ? money(r.fee) : '—'}
    </summary>
    {#each [...c.rates].reverse() as s}<div class="spread line">
        <span>{fmt(s.effective)} · {s.name} · {s.minutes} min</span><strong>
          {money(s.fee)}
          {s.net ? 'net' : ''}
        </strong>
      </div>{/each}
    <small>{ui.label(c.frequency)} · {ui.label(c.billing)} · {ui.label(c.method)}</small>
  </details>
  {#if rows.length}<h3>{t('Sessions', 'Sitzungen', 'Συνεδρίες')}</h3>
    <VisitList {rows} dates />{/if}
  {#if payments.length}<h3>{t('Payments', 'Zahlungen', 'Πληρωμές')}</h3>
    {#each payments as p}
      <div class="spread line">
        <span>{fmt(p.date)} · {ui.label(p.method)}</span><strong class="push">{money(p.amount)}</strong>
        {#if p.reversed}<small>{t('Reversed', 'Storniert', 'Αντιλογίστηκε')}</small>
        {:else}<button class="plain" disabled={!ui.editable} onclick={() => ui.show('reverse', p)}>
            {t('Reverse', 'Stornieren', 'Αντιλογισμός')}
          </button>{/if}
      </div>
    {/each}{/if}
  {#each ui.book.invoices.filter((b) => b.client === c.id).reverse() as b}<button
      class="plain spread"
      onclick={() => ui.show('bill', b)}
    >
      {b.number} · {fmt(b.issued)}
      {b.cancelled ? ui.label('cancelled') : ''} <strong>{money(b.gross)} →</strong>
    </button>{/each}
</div>
