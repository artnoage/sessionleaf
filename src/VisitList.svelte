<script lang="ts">
  import { Check, FileText, Ellipsis, Plus, Banknote } from '@lucide/svelte';
  import { ui, t, money, fmt } from './lib/desk.svelte';
  import { initials, shade, type Visit } from './lib/types';
  let { rows, dates = false }: { rows: Visit[]; dates?: boolean } = $props();
</script>

<div class="tablewrap">
  <table>
    <thead>
      <tr>
        <th>{dates ? t('Date', 'Datum', 'Ημερομηνία') : t('Client', 'Name', 'Πελάτης')}</th><th>
          {t('Service', 'Leistung', 'Υπηρεσία')}
        </th><th class="amount">{t('Fee', 'Honorar', 'Αμοιβή')}</th><th>
          {t('Payment', 'Zahlung', 'Πληρωμή')}
        </th><th>{t('Invoice', 'Rechnung', 'Τιμολόγιο')}</th><th></th>
      </tr>
    </thead>
    <tbody>
      {#each rows as v (v.id)}
        {const c = $derived(ui.client(v.client))}
        {const owed = $derived(ui.due(v))}
        {const inv = $derived(ui.invoiceFor(v.id))}
        <tr>
          <td>
            {#if dates}<button class="plain" onclick={() => ui.show('detail', v)}>
                {fmt(v.date)}
              </button>{:else}<button class="person" onclick={() => ui.show('profile', c)}>
                <span class={'avatar tone' + shade(c.name)}>{initials(c.name)}</span><strong>
                  {c.name}
                </strong>
              </button>{/if}
          </td>
          <td>
            {v.service}<small>
              {v.kind === 'completed' ? v.minutes + ' min' : ui.label(v.kind)}{v.location
                ? ' · ' + v.location
                : ''}
            </small>
          </td>
          <td class="amount"><strong>{money(v.gross)}</strong></td>
          <td>
            {#if !v.gross}—{:else if !owed}<span class="pill paid">
                <Check />{t('Paid', 'Bezahlt', 'Εξοφλήθηκε')}
              </span>
            {:else if owed < v.gross}<button
                class="pill warm"
                disabled={!ui.editable}
                onclick={() => ui.pay(c, [v.id])}
              >
                {money(owed)}
                {t('left', 'offen', 'υπόλοιπο')}
              </button>
            {:else}<button
                class="outline small"
                disabled={!ui.editable || ui.busy}
                onclick={() => ui.mark(v)}
              >
                <Banknote />{t('Mark paid', 'Zahlung buchen', 'Εξόφληση')}
              </button>{/if}
          </td>
          <td>
            {#if inv}<button class="plain small" onclick={() => ui.show('bill', inv)}>
                <FileText />{inv.number}
              </button>{:else if v.gross}<button
                class="plain small"
                disabled={!ui.editable}
                onclick={() => ui.invoice(c.id, [v.id])}
              >
                <Plus />{t('Create', 'Erstellen', 'Έκδοση')}
              </button>{:else}—{/if}
          </td>
          <td>
            <button
              class="icon"
              aria-label={t('Session details', 'Sitzungsdetails', 'Στοιχεία συνεδρίας')}
              onclick={() => ui.show('detail', v)}
            >
              <Ellipsis />
            </button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
