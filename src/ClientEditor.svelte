<script lang="ts">
  import { t, ui, money, fmt } from './lib/desk.svelte';
  import { clone, today, methods, type Client, type Service } from './lib/types';
  import Rate from './Rate.svelte';
  let f = $derived(ui.form as { client: Client; rate: Service; changed: boolean });
  let c = $derived(f.client);
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const data = clone(c);
    data.name = data.name.trim();
    if (f.changed && (f.rate.name || f.rate.fee)) {
      if (!f.rate.name.trim() || !f.rate.fee) {
        ui.error = t(
          'Enter both a service and a fee.',
          'Leistung und Preis angeben.',
          'Συμπληρώστε υπηρεσία και τιμή.',
        );
        return;
      }
      data.rates.push(clone(f.rate));
    }
    const created = !c.id;
    const next = await ui.commit(
      { kind: 'client', data },
      t('Client saved', 'Gespeichert', 'Αποθηκεύτηκε'),
    );
    if (next && ui.page === 'today' && created) ui.chosen = next.result;
  }
</script>

<form class="stack" onsubmit={save}>
  <label>
    {t('Full name', 'Vollständiger Name', 'Ονοματεπώνυμο')}<input
      required
      bind:value={c.name}
      maxlength="100"
      autocomplete="off"
    />
  </label>
  {#if c.id}
    <div class="grid2">
      <label>
        {t('Status', 'Status', 'Κατάσταση')}<select bind:value={c.status}>
          {#each ['Active', 'Paused', 'Inactive'] as k}<option value={k}>{ui.label(k)}</option>{/each}
        </select>
      </label>
      <label>
        {t('Source', 'Quelle', 'Προέλευση')}<select bind:value={c.source}>
          {#each ['Private', 'Platform', 'Referral', 'Other'] as k}<option value={k}>
              {ui.label(k)}
            </option>{/each}
        </select>
      </label>
    </div>
    <label class="inline">
      <input
        type="checkbox"
        bind:checked={f.changed}
        onchange={() => {
          f.rate.effective = today();
        }}
      />{t('Set a new rate', 'Neuen Preis festlegen', 'Νέα τιμή')}
    </label>
  {/if}
  {#if f.changed}
    {#if c.id}<label>
        {t('Effective from', 'Gültig ab', 'Από')}<input
          type="date"
          bind:value={f.rate.effective}
          required
        />
      </label>{/if}
    <Rate bind:value={f.rate} optional={!c.id} />
  {/if}
  <details open={Boolean(c.id)}>
    <summary>
      {t('Contact and billing details', 'Kontakt und Rechnung', 'Επικοινωνία και χρέωση')}
    </summary>
    <div class="stack">
      <div class="grid2">
        <label>Email<input type="email" bind:value={c.email} autocomplete="off" /></label>
        <label>
          {t('Phone', 'Telefon', 'Τηλέφωνο')}<input bind:value={c.phone} autocomplete="off" />
        </label>
      </div>
      <label>
        {t(
          'Billing name, if different',
          'Abweichender Rechnungsname',
          'Επωνυμία χρέωσης, αν διαφέρει',
        )}<input bind:value={c.recipient} placeholder={c.name} />
      </label>
      <label>
        {t('Billing address', 'Rechnungsanschrift', 'Διεύθυνση χρέωσης')}<textarea
          bind:value={c.address}
          rows="3"
          autocomplete="off"></textarea>
      </label>
      <label class="inline">
        <input type="checkbox" bind:checked={c.domestic} />{t(
          'Private recipient in Germany',
          'Privatperson in Deutschland',
          'Ιδιώτης στη Γερμανία',
        )}
      </label>
    </div>
  </details>
  <details>
    <summary>
      {t(
        'Session and payment preferences',
        'Sitzungen und Zahlungen',
        'Προτιμήσεις συνεδριών και πληρωμής',
      )}
    </summary>
    <div class="grid2">
      <label>
        {t('How often', 'Häufigkeit', 'Συχνότητα')}<select bind:value={c.frequency}>
          {#each ['Weekly', 'Biweekly', 'Irregular'] as k}<option value={k}>
              {ui.label(k)}
            </option>{/each}
        </select>
      </label>
      <label>
        {t('Invoice cycle', 'Abrechnung', 'Τιμολόγηση')}<select bind:value={c.billing}>
          {#each ['Per session', 'Monthly'] as k}<option value={k}>{ui.label(k)}</option>{/each}
        </select>
      </label>
      <label>
        {t('Preferred method', 'Zahlungsart', 'Τρόπος πληρωμής')}<select bind:value={c.method}>
          {#each methods as k}<option value={k}>{ui.label(k)}</option>{/each}
        </select>
      </label>
      {#if !c.id}<label>
          {t('Source', 'Quelle', 'Προέλευση')}<select bind:value={c.source}>
            {#each ['Private', 'Platform', 'Referral', 'Other'] as k}<option value={k}>
                {ui.label(k)}
              </option>{/each}
          </select>
        </label>{/if}
    </div>
  </details>
  <div class="actions">
    <button class="primary" disabled={ui.busy}>{t('Save client', 'Speichern', 'Αποθήκευση')}</button>
  </div>
</form>
