<script lang="ts">
  import { ui, t } from './lib/desk.svelte';
  import {
    ArrowRight,
    ArrowLeft,
    Leaf,
    FolderOpen,
    ShieldCheck,
    ArrowUpRight,
    Globe2,
  } from '@lucide/svelte';
  let mode = $state<'new' | 'restore' | 'recover' | 'start'>('start');
  let password = $state(''),
    reset = $state(''),
    again = $state(''),
    usingKey = $state(false);
  function go(m: typeof mode) {
    mode = m;
    password = '';
    reset = '';
    again = '';
    ui.error = '';
    usingKey = m === 'recover';
  }
  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if ((mode === 'new' || usingKey) && again !== (usingKey ? reset : password)) {
      ui.error = t(
        'Passwords do not match.',
        'Passwörter stimmen nicht überein.',
        'Οι κωδικοί δεν ταιριάζουν.',
      );
      return;
    }
    const data = await ui.update({
      kind:
        mode === 'start'
          ? 'unlock'
          : mode === 'recover'
            ? 'unlock'
            : mode === 'restore'
              ? 'restore'
              : 'create',
      password,
      reset: usingKey ? reset : undefined,
    });
    if (data?.recovery) {
      ui.show('recovery', { key: data.recovery });
      data.recovery = '';
    } else if (data && mode === 'restore')
      ui.flash(
        t(
          'Backup restored. Check invoice numbering before issuing.',
          'Wiederhergestellt. Rechnungsnummern prüfen.',
          'Έγινε επαναφορά. Ελέγξτε την αρίθμηση.',
        ),
      );
  }
  let initial = $derived(mode === 'start' && !ui.exists);
</script>

<main class="welcome">
  <section class="scenery"><div class="brand"><img src="/leaf.svg" alt="" />SessionLeaf</div></section>
  <section class="entry">
    <div class="language">
      <Globe2 size={16} /><select
        aria-label="Language"
        value={ui.lang}
        onchange={(e) => ui.choose(e.currentTarget.value)}
      >
        <option value="en">English</option><option value="de">Deutsch</option><option value="el">
          Ελληνικά
        </option>
      </select>
    </div>
    {#if ui.ready}
      <section class="entryInner">
        {#if mode !== 'start'}<button class="plain quiet" onclick={() => go('start')}>
            <ArrowLeft />
            {t('Back', 'Zurück', 'Πίσω')}
          </button>{/if}
        <h1>
          {initial
            ? t('Welcome to SessionLeaf', 'Willkommen bei SessionLeaf', 'Καλώς ήρθατε στο SessionLeaf')
            : mode === 'new'
              ? t('Start a practice', 'Praxis einrichten', 'Νέο γραφείο')
              : mode === 'restore'
                ? t('Restore a backup', 'Sicherung öffnen', 'Επαναφορά αντιγράφου')
                : usingKey
                  ? t('Recover access', 'Zugang wiederherstellen', 'Ανάκτηση πρόσβασης')
                  : t('Welcome back', 'Willkommen zurück', 'Καλώς ήρθατε')}
        </h1>
        {#if initial}
          <p>
            {t(
              'Keep your sessions, payments and invoices together, right here on your computer.',
              'Sitzungen, Zahlungen und Rechnungen zusammen an einem Ort. Direkt auf deinem Computer.',
              'Οι συνεδρίες, οι πληρωμές και τα τιμολόγιά σας σε ένα μέρος, στον υπολογιστή σας.',
            )}
          </p>
          <button class="primary wide" onclick={() => go('new')}>
            {t('Start a practice', 'Praxis einrichten', 'Νέο γραφείο')}<ArrowRight />
          </button>
          <button class="outline wide" onclick={() => ui.update({ kind: 'demo' })} disabled={ui.busy}>
            {t('Try the demo', 'Demo ausprobieren', 'Δοκιμή με δείγμα')}<Leaf />
          </button>
          <button class="plain restore" onclick={() => go('restore')}>
            <FolderOpen />{t(
              'Restore from a backup',
              'Aus Sicherung wiederherstellen',
              'Επαναφορά από αντίγραφο',
            )}
          </button>
        {:else}
          <p>
            {mode === 'new'
              ? t(
                  'Protect your records with a password of at least 10 characters.',
                  'Schütze deine Daten mit mindestens 10 Zeichen.',
                  'Προστατέψτε τα δεδομένα με τουλάχιστον 10 χαρακτήρες.',
                )
              : mode === 'restore'
                ? t(
                    'Enter the backup password, then choose the .sessionleaf file.',
                    'Gib das Passwort ein und wähle die .sessionleaf-Datei.',
                    'Δώστε τον κωδικό και επιλέξτε το αρχείο .sessionleaf.',
                  )
                : usingKey
                  ? t(
                      'Use your saved recovery key and choose a new password.',
                      'Verwende deinen Wiederherstellungsschlüssel und wähle ein neues Passwort.',
                      'Χρησιμοποιήστε το κλειδί ανάκτησης και ορίστε νέο κωδικό.',
                    )
                  : t(
                      'Unlock your local practice.',
                      'Öffne deine lokale Praxis.',
                      'Ξεκλειδώστε το γραφείο σας.',
                    )}
          </p>
          <form class="stack" onsubmit={submit}>
            <label>
              {usingKey
                ? t('Recovery key', 'Wiederherstellungsschlüssel', 'Κλειδί ανάκτησης')
                : t('Password', 'Passwort', 'Κωδικός')}<input
                type="password"
                bind:value={password}
                required
                autocomplete="off"
                minlength={mode === 'new' ? 10 : 1}
              />
            </label>
            {#if usingKey}<label>
                {t('New password', 'Neues Passwort', 'Νέος κωδικός')}<input
                  type="password"
                  bind:value={reset}
                  required
                  minlength="10"
                  autocomplete="new-password"
                />
              </label>{/if}
            {#if mode === 'new' || usingKey}<label>
                {t('Confirm password', 'Passwort wiederholen', 'Επιβεβαίωση κωδικού')}<input
                  type="password"
                  bind:value={again}
                  required
                  autocomplete="new-password"
                />
              </label>{/if}
            <button class="primary wide" disabled={ui.busy}>
              {mode === 'new'
                ? t('Create practice', 'Praxis erstellen', 'Δημιουργία')
                : mode === 'restore'
                  ? t('Choose backup', 'Sicherung auswählen', 'Επιλογή αντιγράφου')
                  : t('Unlock', 'Entsperren', 'Ξεκλείδωμα')}<ArrowRight />
            </button>
          </form>
          {#if mode === 'start'}<div class="spread">
              <button class="plain" onclick={() => go('recover')}>
                {t('Use recovery key', 'Schlüssel verwenden', 'Ανάκτηση')}
              </button><button class="plain" onclick={() => ui.update({ kind: 'demo' })}>
                {t('Demo', 'Demo', 'Δοκιμή')}<ArrowUpRight />
              </button>
            </div>{/if}
          {#if mode === 'restore'}<label class="inline">
              <input type="checkbox" bind:checked={usingKey} />{t(
                'Use recovery key',
                'Schlüssel verwenden',
                'Κλειδί ανάκτησης',
              )}
            </label>{/if}
        {/if}
        {#if ui.error}<div class="alert" role="alert">{ui.error}</div>{/if}
      </section>
    {/if}
    <footer>
      <ShieldCheck size={17} />{t(
        'Works offline · No account required',
        'Funktioniert offline · Kein Konto nötig',
        'Εκτός σύνδεσης · Χωρίς λογαριασμό',
      )}
    </footer>
  </section>
</main>
