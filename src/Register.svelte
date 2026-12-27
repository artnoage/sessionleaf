<script lang="ts">
  import {
    CheckCheck,
    ChevronLeft,
    ChevronRight,
    CalendarDays,
    Search,
    Plus,
    UserPlus,
    SlidersHorizontal,
    X,
    CornerDownLeft,
    CalendarCheck,
    Wallet,
    Clock3,
  } from '@lucide/svelte';
  import { ui, t, money, fmt } from './lib/desk.svelte';
  import { today, day, match, rate, initials, shade, sum, type Client } from './lib/types';
  import VisitList from './VisitList.svelte';
  let rows = $derived(ui.visits.filter((v) => v.date === ui.date).reverse());
  let earned = $derived(sum(rows, (v) => v.gross));
  let received = $derived(
    sum(
      ui.book.payments,
      (p) => (p.date === ui.date ? p.amount : 0) - (p.reversed === ui.date ? p.amount : 0),
    ),
  );
  let left = $derived(sum(rows, ui.due));
  let suggestions = $derived(
    ui.book.clients
      .filter((c) => c.status !== 'Inactive' && match(c.name + ' ' + ui.code(c), ui.search))
      .reverse()
      .slice(0, 6),
  );
  let show = $state(false);
  let index = $state(0);
  let dateInput: HTMLInputElement;
  let active = $derived(ui.chosen ? ui.client(ui.chosen) : null);
  let query = $state<HTMLInputElement>();
  let submit = $state<HTMLButtonElement>();
  function choose(c: Client) {
    ui.chosen = c.id;
    show = false;
    index = 0;
    setTimeout(() => submit?.focus(), 0);
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      show = false;
      query?.blur();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (suggestions[index]) {
        choose(suggestions[index]);
      } else {
        ui.edit(undefined, ui.search);
        show = false;
      }
    } else if (['ArrowDown', 'ArrowUp'].includes(e.key)) {
      e.preventDefault();
      show = true;
      index = Math.max(0, Math.min(suggestions.length - 1, index + (e.key === 'ArrowDown' ? 1 : -1)));
    }
  }
  function change(date: string) {
    if (date && date <= today()) {
      ui.date = date;
      ui.chosen = '';
      ui.search = '';
    }
  }
  function pick() {
    if (dateInput.showPicker) {
      try {
        dateInput.showPicker();
        return;
      } catch {}
    }
    dateInput.focus();
    dateInput.click();
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (!ui.modal && e.key === '/' && query && !(e.target instanceof HTMLInputElement)) {
      e.preventDefault();
      query.focus();
    }
  }}
/>
<header class="pageHeading">
  <div>
    <div class="eyebrow">
      {fmt(ui.date, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })}
    </div>
    <h1>
      {ui.date === today()
        ? t('Today', 'Heute', 'Σήμερα')
        : ui.date === day(today(), -1)
          ? t('Yesterday', 'Gestern', 'Χθες')
          : fmt(ui.date, { day: 'numeric', month: 'long' })}
    </h1>
  </div>
  <div class="row">
    {#if ui.date !== today()}<button class="plain" onclick={() => change(today())}>
        {t('Today', 'Heute', 'Σήμερα')}
      </button>{/if}
    <div class="dateGroup">
      <button class="icon" aria-label="Previous day" onclick={() => change(day(ui.date, -1))}>
        <ChevronLeft />
      </button>
      <button class="icon" aria-label="Choose date" onclick={pick}><CalendarDays /></button>
      <input
        type="date"
        aria-label="Date"
        max={today()}
        value={ui.date}
        bind:this={dateInput}
        onchange={(e) => change(e.currentTarget.value)}
      />
      <button
        class="icon"
        aria-label="Next day"
        disabled={ui.date >= today()}
        onclick={() => change(day(ui.date, 1))}
      >
        <ChevronRight />
      </button>
    </div>
  </div>
</header>
{#if rows.length || received}
  <section class="summary">
    <div>
      <span><CalendarCheck />{t('Fees earned', 'Honorare', 'Αμοιβές')}</span><strong>
        {money(earned)}
      </strong>
    </div>
    <div>
      <span><Wallet />{t('Received', 'Eingänge', 'Εισπράξεις')}</span><strong>{money(received)}</strong>
    </div>
    <div>
      <span><Clock3 />{t('Still due', 'Noch offen', 'Υπόλοιπο')}</span><strong>{money(left)}</strong>
    </div>
  </section>
{/if}
{#if ui.editable}
  <section
    class="entryBar"
    onfocusout={(e) => {
      if (!e.currentTarget.contains(e.relatedTarget as Node)) show = false;
    }}
  >
    {#if active}
      {const r = $derived(rate(active, ui.date))}
      <div class="person">
        <span class={'avatar tone' + shade(active.name)}>{initials(active.name)}</span><strong>
          {active.name}
        </strong><button
          class="icon"
          aria-label="Clear"
          onclick={() => {
            ui.chosen = '';
            ui.search = '';
          }}
        >
          <X />
        </button>
      </div>
      <button class="plain editRate" onclick={() => ui.session(active)}>
        {r.name || t('Set fee', 'Honorar festlegen', 'Ορισμός τιμής')}{r.fee
          ? ' · ' + money(r.fee) + (r.net ? ' net' : '')
          : ''}<SlidersHorizontal />
      </button>
      <button class="primary" bind:this={submit} disabled={ui.busy} onclick={() => ui.quick(active)}>
        {t('Add session', 'Eintragen', 'Προσθήκη')}
        <CornerDownLeft />
      </button>
    {:else}
      <div class="finder">
        <Search />
        <input
          bind:this={query}
          type="text"
          autocomplete="off"
          placeholder={t(
            'Find a client to add a session…',
            'Name für neue Sitzung suchen…',
            'Αναζήτηση πελάτη για νέα συνεδρία…',
          )}
          bind:value={ui.search}
          oninput={() => {
            show = true;
            index = 0;
          }}
          onkeydown={key}
          onfocus={() => (show = true)}
        />
        <kbd>/</kbd>
        {#if show && (ui.search || suggestions.length)}
          <div class="suggest">
            {#each suggestions as c, i}
              {const r = $derived(rate(c, ui.date))}
              <button
                class={{ highlight: index === i }}
                onmousedown={(e) => e.preventDefault()}
                onclick={() => choose(c)}
              >
                <span class={'avatar tone' + shade(c.name)}>{initials(c.name)}</span><strong>
                  {c.name}
                </strong><span class="muted">{ui.code(c)}</span><span class="push">
                  {r.name}
                  {r.fee ? ' · ' + money(r.fee) : ''}
                </span>
              </button>
            {/each}
            <button
              onmousedown={(e) => e.preventDefault()}
              onclick={() => {
                show = false;
                ui.edit(undefined, ui.search);
              }}
            >
              <UserPlus />{t('Add a new client', 'Neue Person anlegen', 'Νέος πελάτης')}
              {ui.search}
            </button>
          </div>
        {/if}
      </div>
      <button
        class="primary"
        onclick={() => {
          ui.edit(undefined, ui.search);
          show = false;
        }}
      >
        <Plus />{t('New client', 'Neue Person', 'Νέος πελάτης')}
      </button>
    {/if}
  </section>
{/if}
<div class="sectionTitle">
  <h2>{t('Sessions', 'Sitzungen', 'Συνεδρίες')} <span class="count">{rows.length}</span></h2>
  {#if !ui.draftStatus}<span class="muted row saved">
      <CheckCheck />{ui.busy
        ? t('Saving…', 'Speichern…', 'Αποθήκευση…')
        : ui.space?.demo
          ? t('Temporary demo', 'Temporäre Demo', 'Προσωρινό δείγμα')
          : t('Saved locally', 'Lokal gespeichert', 'Τοπική αποθήκευση')}
    </span>{/if}
</div>
{#if rows.length}<VisitList {rows} />{:else}
  <section class="empty">
    <CalendarDays />
    <h2>{t('No sessions recorded', 'Noch keine Sitzungen', 'Καμία συνεδρία ακόμη')}</h2>
    <p>
      {t(
        'Choose a client above or add your first client to record a visit.',
        'Wähle oben einen Namen oder lege einen neuen Kontakt an.',
        'Επιλέξτε ή προσθέστε έναν πελάτη για να καταχωρίσετε συνεδρία.',
      )}
    </p>
    {#if ui.editable && !ui.book.clients.length}<button class="plain" onclick={() => ui.show('import')}>
        {t(
          'Import clients from Excel or CSV',
          'Kontakte aus Excel oder CSV laden',
          'Εισαγωγή πελατών από Excel ή CSV',
        )}
      </button>{/if}
  </section>
{/if}
