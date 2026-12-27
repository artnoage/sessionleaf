<script lang="ts">
  import { Plus, Search, Upload, Download, Wallet, Users } from '@lucide/svelte';
  import { ui, money, fmt, t } from './lib/desk.svelte';
  import { match, initials, shade, byDate, sum } from './lib/types';
  let due = $derived(ui.page === 'outstanding');
  let status = $state(''),
    source = $state(''),
    until = $state(''),
    minimum = $state(0),
    sort = $state('name');
  let filtered = $derived(
    ui.book.clients
      .map((c) => {
        const visits = ui.outstanding(c.id).filter((v) => !until || v.date <= until);
        return { c, visits, total: sum(visits, ui.due) };
      })
      .filter(
        ({ c, visits, total }) =>
          match([c.name, c.recipient, c.email, c.phone, ui.code(c)].join(' '), ui.search) &&
          (!due
            ? (!status || c.status === status) && (!source || c.source === source)
            : visits.length > 0 && total >= Math.round(minimum * 100)),
      )
      .sort((a, b) => (sort === 'name' ? a.c.name.localeCompare(b.c.name) : b.total - a.total)),
  );
</script>

<header class="pageHeading">
  <div>
    <div class="eyebrow">
      {due
        ? money(sum(filtered, (r) => r.total))
        : filtered.length + ' ' + t('clients', 'Kontakte', 'πελάτες')}
    </div>
    <h1>
      {due ? t('Outstanding', 'Offene Beträge', 'Εκκρεμότητες') : t('Clients', 'Klienten', 'Πελάτες')}
    </h1>
  </div>
  {#if !due}<div class="row">
      <button
        class="outline"
        aria-label="Export"
        title="Export"
        onclick={() => ui.show('export', { what: 'clients' })}
      >
        <Download />
      </button><button class="outline" disabled={!ui.editable} onclick={() => ui.show('import')}>
        <Upload />{t('Import', 'Import', 'Εισαγωγή')}
      </button><button class="primary" disabled={!ui.editable} onclick={() => ui.edit()}>
        <Plus />{t('New client', 'Neue Person', 'Νέος πελάτης')}
      </button>
    </div>{/if}
</header>
<section class="toolbar">
  <div class="search">
    <Search /><input
      placeholder={t('Find a client…', 'Person suchen…', 'Αναζήτηση…')}
      bind:value={ui.search}
    />
  </div>
  {#if due}
    <label class="inline">{t('Through', 'Bis', 'Έως')}<input type="date" bind:value={until} /></label>
    <label class="inline">
      Min. € <input type="number" min="0" step="0.01" style="width:92px" bind:value={minimum} />
    </label>
  {:else}
    <select aria-label="Status" bind:value={status}>
      <option value="">
        {t('All statuses', 'Alle Status', 'Κατάσταση')}
      </option>{#each ['Active', 'Paused', 'Inactive'] as s}<option value={s}>
          {ui.label(s)}
        </option>{/each}
    </select>
    <select aria-label="Source" bind:value={source}>
      <option value="">
        {t('All sources', 'Alle Quellen', 'Προέλευση')}
      </option>{#each [...new Set(ui.book.clients.map((c) => c.source))] as s}<option value={s}>
          {ui.label(s)}
        </option>{/each}
    </select>
  {/if}
  <select aria-label="Sort" bind:value={sort}>
    <option value="name">A – Z</option><option value="amount">
      {t('Highest due', 'Betrag ↓', 'Ποσό ↓')}
    </option>
  </select>
</section>
{#if filtered.length}
  <div class="tablewrap">
    <table>
      <thead>
        <tr>
          <th>{t('Client', 'Name', 'Πελάτης')}</th><th>
            {due
              ? t('Oldest session', 'Älteste Sitzung', 'Παλαιότερη')
              : t('Status', 'Status', 'Κατάσταση')}
          </th><th>
            {due ? t('Sessions', 'Sitzungen', 'Συνεδρίες') : t('Source', 'Quelle', 'Προέλευση')}
          </th><th class="amount">{t('Due', 'Offen', 'Οφειλή')}</th><th></th>
        </tr>
      </thead>
      <tbody>
        {#each filtered as { c, total, visits } (c.id)}
          <tr>
            <td>
              <button class="person" onclick={() => ui.show('profile', c)}>
                <span class={'avatar tone' + shade(c.name)}>{initials(c.name)}</span>
                <div><strong>{c.name}</strong><small>{ui.code(c)}</small></div>
              </button>
            </td>
            <td>
              {#if due}{fmt(visits[0].date)}{:else}<span
                  class={['pill', { paid: c.status === 'Active' }]}
                >
                  {ui.label(c.status)}
                </span>{/if}
            </td>
            <td>{due ? visits.length : ui.label(c.source)}</td>
            <td class="amount">
              <strong>{money(total)}</strong>{#if ui.book.credits[c.id]}<small>
                  {money(ui.book.credits[c.id])}
                  {t('credit', 'Guthaben', 'πίστωση')}
                </small>{/if}
            </td>
            <td>
              {#if due}<button
                  class="outline small"
                  disabled={!ui.editable}
                  onclick={() =>
                    ui.pay(
                      c,
                      visits.map((v) => v.id),
                    )}
                >
                  <Wallet />{t('Record payment', 'Zahlung', 'Πληρωμή')}
                </button>{:else}<button class="plain" onclick={() => ui.show('profile', c)}>
                  {t('Open', 'Öffnen', 'Προβολή')} →
                </button>{/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else}
  <div class="empty">
    <Users />
    <h2>
      {due
        ? t('Nothing outstanding', 'Keine offenen Beträge', 'Δεν υπάρχουν οφειλές')
        : t('No matching clients', 'Keine Treffer', 'Δεν βρέθηκαν πελάτες')}
    </h2>
  </div>
{/if}
