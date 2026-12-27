<script lang="ts">
  import { onMount } from 'svelte';
  import {
    CalendarDays,
    Wallet,
    Users,
    Files,
    ChartNoAxesCombined,
    Settings2,
    LockKeyhole,
    LogOut,
    CheckCheck,
    ShieldAlert,
    X,
    Leaf,
    RotateCcw,
  } from '@lucide/svelte';
  import Welcome from './Welcome.svelte';
  import Register from './Register.svelte';
  import People from './People.svelte';
  import Invoices from './Invoices.svelte';
  import Finance from './Finance.svelte';
  import Settings from './Settings.svelte';
  import Dialogs from './Dialogs.svelte';
  import { ui, t, type Page } from './lib/desk.svelte';
  import { initials, today } from './lib/types';
  let navigation = $derived([
    ['today', CalendarDays, t('Today', 'Heute', 'Σήμερα')],
    ['outstanding', Wallet, t('Outstanding', 'Offene Beträge', 'Εκκρεμότητες')],
    ['clients', Users, t('Clients', 'Klienten', 'Πελάτες')],
    ['invoices', Files, t('Invoices', 'Rechnungen', 'Τιμολόγια')],
    ['finances', ChartNoAxesCombined, t('Finances', 'Finanzen', 'Οικονομικά')],
  ] as const);
  function navigate(page: Page) {
    if (page === 'today') ui.date = today();
    ui.nav(page);
  }
  let last = Date.now();
  const vatReview = $derived.by(() => {
    if (!ui.space || ui.page === 'settings') return false;
    const p = ui.practice;
    const { crossed, priorCrossed, warning, nextYear } = ui.book.tax_info;
    const status = p.change && p.change <= today() ? p.next_tax : p.tax;
    return (
      status === 'small' &&
      (crossed || priorCrossed || warning || nextYear || p.rule_year !== new Date().getFullYear())
    );
  });
  onMount(() => {
    ui.start();
    const touch = () => {
      last = Date.now();
    };
    const events = ['pointerdown', 'keydown', 'pointermove', 'wheel', 'focus'];
    events.forEach((key) => window.addEventListener(key, touch));
    const timer = setInterval(() => {
      if (ui.space && !ui.space.demo && Date.now() - last >= 15 * 60 * 1000) ui.lock();
    }, 5000);
    return () => {
      clearInterval(timer);
      events.forEach((key) => window.removeEventListener(key, touch));
    };
  });
  $effect(() => {
    ui.watchDraft();
  });
  $effect(() => {
    document.documentElement.lang = ui.lang;
  });
</script>

{#if !ui.space}
  <Welcome />
{:else}
  <div class="shell">
    <aside>
      <div class="brand"><img src="/leaf.svg" alt="" />SessionLeaf</div>
      <nav>
        {#each navigation as [id, Icon, label]}
          <button
            class={{ current: id === ui.page }}
            aria-current={id === ui.page ? 'page' : undefined}
            onclick={() => navigate(id)}
          >
            <Icon />{label}
            {#if id === 'outstanding' && ui.active.length}<span class="count">
                {ui.active.length}
              </span>{/if}
          </button>
        {/each}
      </nav>
      <div class="sideBottom">
        {#if ui.space.demo}<div class="demo">
            <Leaf />{t('Demo practice', 'Demopraxis', 'Δείγμα')}
          </div>{/if}
        <button class={{ current: ui.page === 'settings' }} onclick={() => ui.nav('settings')}>
          <Settings2 />{t('Settings', 'Einstellungen', 'Ρυθμίσεις')}
        </button>
        <div class="identity">
          <span class="avatar">{initials(ui.practice.name) || 'SL'}</span>
          <div>
            <strong>{ui.practice.name || t('My practice', 'Meine Praxis', 'Το γραφείο μου')}</strong>
            <button class="plain" onclick={() => ui.lock()}>
              {#if ui.space.demo}<LogOut />{t(
                  'Leave demo',
                  'Demo verlassen',
                  'Έξοδος',
                )}{:else}<LockKeyhole />{t('Lock practice', 'Sperren', 'Κλείδωμα')}{/if}
            </button>
          </div>
        </div>
      </div>
    </aside>
    <main class="content">
      <div class="container">
        {#if ui.space.moved}<div class="banner">
            <LockKeyhole />
            {t(
              'Read-only after transfer',
              'Schreibgeschützt nach Übertragung',
              'Μόνο ανάγνωση μετά τη μεταφορά',
            )}<button onclick={() => ui.show('resume')}>
              {t('Resume here', 'Hier fortsetzen', 'Συνέχεια εδώ')}
            </button>
          </div>{/if}
        {#if ui.space.warning || ui.draftStatus}<div class="alert">
            <ShieldAlert />{ui.draftStatus || ui.message(ui.space.warning)}
          </div>{/if}
        {#if vatReview}
          <div class="banner">
            <ShieldAlert />
            {ui.practice.rule_year !== new Date().getFullYear()
              ? t(
                  'Update the VAT tracking year.',
                  'Kalenderjahr für Umsatzsteuer prüfen.',
                  'Ενημερώστε το έτος παρακολούθησης ΦΠΑ.',
                )
              : t(
                  'Review your small business turnover limits.',
                  'Kleinunternehmergrenzen prüfen.',
                  'Ελέγξτε τα όρια εσόδων μικρών επιχειρήσεων.',
                )}
            <button onclick={() => ui.nav('settings')}>{t('Review', 'Prüfen', 'Έλεγχος')}</button>
          </div>
        {/if}
        {#if ui.error && !ui.modal}<div role="alert" class="alert">
            {ui.error}<button class="plain" aria-label="Close" onclick={() => (ui.error = '')}>
              <X />
            </button>
          </div>{/if}
        {#if ui.book.drafts?.kind && !ui.modal && ui.editable}
          <div class="banner">
            <RotateCcw />{t(
              'You have an unfinished draft',
              'Gespeicherter Entwurf',
              'Αποθηκευμένο προσχέδιο',
            )}
            <button onclick={() => ui.show(ui.book.drafts.kind!, ui.book.drafts.data)}>
              {t('Resume', 'Öffnen', 'Συνέχεια')}
            </button>
            <button
              class="plain"
              onclick={async () => {
                await ui.saveDraft({});
                ui.book.drafts = {};
              }}
            >
              {t('Discard', 'Verwerfen', 'Απόρριψη')}
            </button>
          </div>
        {/if}
        {#if ui.page === 'today'}<Register />
        {:else if ui.page === 'outstanding' || ui.page === 'clients'}{#key ui.page}<People />{/key}
        {:else if ui.page === 'invoices'}<Invoices />
        {:else if ui.page === 'finances'}<Finance />
        {:else}<Settings />{/if}
      </div>
    </main>
    {#if ui.modal}{#key ui.modal}<Dialogs />{/key}{/if}
    {#if ui.notice}<div class="toast" role="status">
        <CheckCheck />{ui.notice}{#if ui.undo}<button class="plain" onclick={() => ui.reverse(ui.undo)}>
            {t('Undo', 'Rückgängig', 'Αναίρεση')}
          </button>{/if}
      </div>{/if}
  </div>
{/if}
