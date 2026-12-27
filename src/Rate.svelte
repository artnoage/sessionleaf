<script lang="ts">
  import { ui, t, money } from './lib/desk.svelte';
  import { clone, type Service } from './lib/types';
  import Cash from './Cash.svelte';
  let {
    value = $bindable(),
    catalog = true,
    required = true,
    optional = false,
  }: { value: Service; catalog?: boolean; required?: boolean; optional?: boolean } = $props();
  function choose(s: Service) {
    const effective = value.effective;
    value = { ...clone(s), effective };
  }
</script>

{#if catalog && ui.practice.services.length}
  <div class="row wrap">
    {#each ui.practice.services as s}<button type="button" class="small" onclick={() => choose(s)}>
        {s.name} · {money(s.fee)}
      </button>{/each}
  </div>
{/if}
<div class="grid2">
  <label>
    {t('Service', 'Leistung', 'Υπηρεσία')}<input
      bind:value={value.name}
      placeholder={t('Individual', 'Einzelberatung', 'Ατομική')}
      required={!optional}
      maxlength="75"
    />
  </label>
  <Cash
    label={t('Fee', 'Honorar', 'Αμοιβή')}
    bind:amount={value.fee}
    required={!optional && required}
    minimum={required ? 0.01 : 0}
  />
  <label>
    {t('Duration (min)', 'Dauer (Min.)', 'Διάρκεια (λεπτά)')}<input
      type="number"
      bind:value={value.minutes}
      min="1"
      max="1440"
      required={!optional}
    />
  </label>
  <label>
    {t('Location', 'Ort', 'Τοποθεσία')}<input
      bind:value={value.location}
      placeholder={t('Office or online', 'Praxis oder online', 'Γραφείο ή online')}
    />
  </label>
</div>
<details open={value.net || value.exempt}>
  <summary>{t('VAT options', 'Umsatzsteuer', 'ΦΠΑ')}</summary>
  <div class="stack">
    <label class="inline">
      <input type="checkbox" bind:checked={value.net} />{t(
        'Add applicable VAT on top of this fee',
        'Zutreffende Umsatzsteuer aufschlagen',
        'Προσθήκη ΦΠΑ στην τιμή, αν ισχύει',
      )}
    </label>
    <label class="inline">
      <input type="checkbox" bind:checked={value.exempt} />{t(
        'Confirmed medical exemption under §4 no. 14(a) UStG',
        'Bestätigte Heilbehandlung nach §4 Nr. 14a UStG',
        'Επιβεβαιωμένη απαλλαγή §4 αρ. 14α UStG',
      )}
    </label>
  </div>
</details>
