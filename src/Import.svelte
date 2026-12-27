<script lang="ts">
  import { ui, send, t } from './lib/desk.svelte';
  import { client } from './lib/types';
  let rows = $state<string[][]>([]);
  let map = $state<Record<string, number>>({});
  let fields = $derived([
    ['name', t('Name', 'Name', 'Όνομα')],
    ['recipient', t('Billing name', 'Rechnungsname', 'Επωνυμία')],
    ['address', t('Address', 'Anschrift', 'Διεύθυνση')],
    ['email', 'Email'],
    ['phone', t('Phone', 'Telefon', 'Τηλέφωνο')],
  ]);
  async function load() {
    const data = await ui.raw({ kind: 'readClients' }, '');
    if (!data) return;
    rows = data;
    for (const [key, label] of fields)
      map[key] = rows[0].findIndex((x) => [label.toLowerCase(), key].includes(x.toLowerCase()));
  }
  let preview = $derived.by(() => {
    const seen = new Set(ui.book.clients.map((c) => c.name.toLowerCase()));
    return rows.slice(1).map((row) => {
      const c = Object.assign(
        client(),
        Object.fromEntries(fields.map(([key]) => [key, row[map[key]] || ''])),
      );
      const skip = !c.name || seen.has(c.name.toLowerCase());
      seen.add(c.name.toLowerCase());
      return { c, skip };
    });
  });
  let selected = $derived(preview.filter((r) => !r.skip).map((r) => r.c));
</script>

<div class="stack">
  <p>
    {t(
      'Select a client list with column headers. The first worksheet is used. Blank and duplicate names are skipped.',
      'Erste Tabelle mit Spaltennamen. Leere und doppelte Namen werden übersprungen.',
      'Επιλέξτε λίστα με κεφαλίδες. Θα χρησιμοποιηθεί το πρώτο φύλλο, χωρίς κενά ή διπλά ονόματα.',
    )}
  </p>
  <button class="outline" onclick={load}>
    {t('Select file', 'Datei wählen', 'Επιλογή αρχείου')} · CSV / XLSX
  </button>
  {#if rows.length}
    <div class="grid2">
      {#each fields as [key, title]}
        <label>
          {title}<select bind:value={map[key]}>
            <option value={-1}>—</option>{#each rows[0] as h, i}<option value={i}>{h}</option>{/each}
          </select>
        </label>
      {/each}
    </div>
    <div class="choiceList">
      {#each preview as row}
        <div class="spread line">
          <span>{row.c.name || '—'}</span><small>{row.c.email}</small>{#if row.skip}<span>
              {t('Skip', 'Überspringen', 'Παράλειψη')}
            </span>{/if}
        </div>
      {/each}
    </div>
    <div class="actions">
      <button
        class="primary"
        disabled={!selected.length || ui.busy}
        onclick={() =>
          ui.commit(
            { kind: 'import', data: selected },
            t('Clients imported', 'Import abgeschlossen', 'Η εισαγωγή ολοκληρώθηκε'),
          )}
      >
        {t('Import', 'Importieren', 'Εισαγωγή')} · {selected.length}
      </button>
    </div>
  {/if}
</div>
