<script lang="ts">
  import { ui, t, money, fmt } from './lib/desk.svelte';
  import { today, rate, statuses, methods, sum, type Visit } from './lib/types';
  import Rate from './Rate.svelte';
  import Cash from './Cash.svelte';
  let f = $derived(ui.form);
  let c = $derived(ui.client(f.client));
  let eligible = $derived(ui.outstanding(f.client));
  let selected = $derived(eligible.filter((v) => f.ids?.includes(v.id)));
  let due = $derived(sum(selected, ui.due));
  let credit = $derived(ui.book.credits[f.client] || 0);
  function toggle(v: Visit) {
    f.ids = f.ids.includes(v.id) ? f.ids.filter((id: string) => id !== v.id) : [...f.ids, v.id];
    f.amount = f.method === 'credit' ? Math.min(credit, due) : due;
  }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (ui.modal === 'payment') {
      await ui.commit(
        { kind: 'payment', ...f, ids: selected.map((v) => v.id) },
        t('Payment recorded', 'Zahlung gespeichert', 'Καταχωρήθηκε πληρωμή'),
      );
    } else {
      await ui.commit(
        { kind: 'session', ...f },
        t('Session recorded', 'Sitzung gespeichert', 'Η συνεδρία αποθηκεύτηκε'),
      );
    }
  }
</script>

<form class="stack" onsubmit={save}>
  <div class="spread">
    <h3>{c.name}</h3>
    <span class="muted">{ui.code(c)}</span>
  </div>
  {#if ui.modal === 'session'}
    <div class="grid2">
      <label>
        {t('Session date', 'Sitzungsdatum', 'Ημερομηνία συνεδρίας')}<input
          type="date"
          bind:value={f.date}
          required
          max={today()}
          onchange={(e) => {
            if (!f.id) f.service = rate(c, e.currentTarget.value);
          }}
        />
      </label>
      <label>
        {t('Status', 'Status', 'Κατάσταση')}<select bind:value={f.status}>
          {#each statuses as s}<option value={s}>{ui.label(s)}</option>{/each}
        </select>
      </label>
    </div>
    {#if f.status === 'no-show'}
      <label class="inline">
        <input type="checkbox" bind:checked={f.chargeNoShow} />{t(
          'Charge a no-show fee',
          'Ausfallhonorar berechnen',
          'Χρέωση απουσίας',
        )}
      </label>
    {/if}
    {#if f.status === 'cancelled' || (f.status === 'no-show' && !f.chargeNoShow)}
      <p>{t('No fee will be charged.', 'Es wird kein Honorar berechnet.', 'Δεν θα υπάρξει χρέωση.')}</p>
    {:else}
      <Rate bind:value={f.service} />
      {#if !f.id && c.rates.length === 0 && f.status === 'completed'}
        <label class="inline">
          <input type="checkbox" bind:checked={f.rememberRate} />{t(
            'Use this rate for future sessions',
            'Diesen Preis für künftige Sitzungen nutzen',
            'Χρήση της ίδιας τιμής σε επόμενες συνεδρίες',
          )}
        </label>
      {:else}
        <p>
          {t(
            'Changes apply to this visit only.',
            'Änderungen gelten nur für diese Sitzung.',
            'Οι αλλαγές ισχύουν μόνο για αυτή τη συνεδρία.',
          )}
        </p>
      {/if}
    {/if}
  {:else}
    {#if eligible.length}
      <section class="choiceList">
        {#each eligible as v}
          <label class="inline">
            <input type="checkbox" checked={f.ids.includes(v.id)} onchange={() => toggle(v)} />{fmt(
              v.date,
            )} · {v.service}<strong class="push">{money(ui.due(v))}</strong>
          </label>
        {/each}
      </section>
    {/if}
    <div class="grid2">
      <label>
        {t('Payment date', 'Zahlungsdatum', 'Ημερομηνία πληρωμής')}<input
          type="date"
          required
          max={today()}
          bind:value={f.date}
        />
      </label>
      <label>
        {t('Method', 'Zahlungsart', 'Τρόπος')}<select
          bind:value={f.method}
          onchange={(e) => {
            if (e.currentTarget.value === 'credit') f.amount = Math.min(due, credit);
          }}
        >
          {#each methods as s}<option value={s}>{ui.label(s)}</option>{/each}
          {#if credit}<option value="credit">
              {t('Apply credit', 'Guthaben nutzen', 'Χρήση πίστωσης')} · {money(credit)}
            </option>{/if}
        </select>
      </label>
    </div>
    <Cash label={t('Amount', 'Betrag', 'Ποσό')} bind:amount={f.amount} minimum={0.01} />
    <div class="soft">
      <div class="spread">
        {t('Applied to visits', 'Für Sitzungen', 'Στις συνεδρίες')}<strong>
          {money(Math.min(due, f.amount))}
        </strong>
      </div>
      <div class="spread">
        {t('Remaining due', 'Restbetrag', 'Υπόλοιπο')}<strong>
          {money(Math.max(0, due - f.amount))}
        </strong>
      </div>
    </div>
    {#if f.amount > due && f.method !== 'credit'}<label class="inline">
        <input type="checkbox" required bind:checked={f.advance} />{t(
          'Keep as client credit',
          'Als Guthaben speichern',
          'Αποθήκευση πίστωσης',
        )} · {money(f.amount - due)}
      </label>{/if}
  {/if}
  <div class="actions">
    <button class="primary" disabled={ui.busy}>
      {ui.modal === 'payment'
        ? t('Save payment', 'Zahlung speichern', 'Αποθήκευση πληρωμής')
        : t('Save session', 'Sitzung speichern', 'Αποθήκευση συνεδρίας')}
    </button>
  </div>
</form>
