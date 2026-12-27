<script lang="ts">
  import { Plus, Download, FolderOpen, Laptop, LockKeyhole, Pencil, ShieldCheck } from '@lucide/svelte';
  import { ui, t, money } from './lib/desk.svelte';
  import { service } from './lib/types';
  let p = $derived(ui.practice);
  let info = $derived(ui.book.tax_info);
  let space = $derived(ui.space!);
</script>

<header class="pageHeading">
  <h1>{t('Settings', 'Einstellungen', 'Ρυθμίσεις')}</h1>
  <select
    aria-label="Language"
    style="width:auto"
    value={ui.lang}
    onchange={(e) => ui.choose(e.currentTarget.value)}
  >
    <option value="en">English</option><option value="de">Deutsch</option><option value="el">
      Ελληνικά
    </option>
  </select>
</header>
<div class="stack">
  <section class="card stack">
    <div class="spread">
      <div>
        <h2>{t('Practice & invoices', 'Praxis & Rechnungen', 'Γραφείο και τιμολόγια')}</h2>
        <p>
          {p.name ||
            t(
              'Add your professional details before issuing invoices.',
              'Bitte vor der ersten Rechnung die Praxisdaten ergänzen.',
              'Προσθέστε τα στοιχεία σας πριν την έκδοση τιμολογίου.',
            )}
        </p>
      </div>
      <button class="outline" disabled={!ui.editable} onclick={() => ui.show('settings', p)}>
        <Pencil />{t('Edit', 'Ändern', 'Αλλαγή')}
      </button>
    </div>
    <div class="spread line">
      <span>{t('Next invoice', 'Nächste Rechnung', 'Επόμενο τιμολόγιο')}</span><strong>
        {p.prefix + String(p.next).padStart(4, '0')} · {p.language.toUpperCase()}
      </strong>
    </div>
    <div class="spread">
      <span>{t('Tax treatment', 'Besteuerung', 'Φορολογικό καθεστώς')}</span><strong>
        {p.tax === 'small'
          ? '§19 UStG'
          : p.tax === 'vat'
            ? p.vat / 100 + '% VAT'
            : t('To confirm', 'Zu bestätigen', 'Προς επιβεβαίωση')}{p.change
          ? ' → ' +
            (p.next_tax === 'small' ? '§19 UStG' : p.vat / 100 + '% VAT') +
            ' · ' +
            ui.fmt(p.change)
          : ''}
      </strong>
    </div>
    {#if p.tax === 'small' || (p.change && p.next_tax === 'small')}
      <div class="soft">
        <div class="spread">
          <strong>
            {t('Estimated qualifying receipts', 'Geschätzter Gesamtumsatz', 'Εκτίμηση εσόδων')} · {p.rule_year}
          </strong><span>{money(info.received)} / {money(info.limit)}</span>
        </div>
        <progress max={info.limit} value={Math.max(0, info.received)}></progress>
        <small>
          {t('Next-year eligibility limit', 'Grenze für das Folgejahr', 'Όριο για το επόμενο έτος')} · {money(
            p.prior_limit,
          )} · {p.rule_note}
        </small>
        {#if info.crossed || info.priorCrossed}<div class="alert">
            {t(
              'Review VAT now. The applicable limit was exceeded.',
              'Grenze überschritten. Besteuerung jetzt prüfen.',
              'Υπέρβαση ορίου. Ελέγξτε το καθεστώς ΦΠΑ.',
            )}
          </div>
        {:else if info.nextYear || info.warning}<div class="alert">
            {info.nextYear
              ? t(
                  'Review next year’s VAT status with your adviser.',
                  'Besteuerung im Folgejahr prüfen.',
                  'Ελέγξτε το καθεστώς του επόμενου έτους.',
                )
              : t('Close to the current limit.', 'Grenze bald erreicht.', 'Πλησιάζετε το όριο.')}
          </div>{/if}
      </div>{/if}
  </section>
  <section class="card stack">
    <div class="spread">
      <h2>{t('Services & fees', 'Leistungen & Preise', 'Υπηρεσίες και τιμές')}</h2>
      <button
        class="outline"
        disabled={!ui.editable}
        onclick={() => ui.show('rate', { index: -1, value: service() })}
      >
        <Plus />{t('Service', 'Leistung', 'Υπηρεσία')}
      </button>
    </div>
    <p>
      {t(
        'Use these as starting prices. Agreed client rates stay in the client profile.',
        'Vorlagen für neue Vereinbarungen. Individuelle Preise stehen im Profil.',
        'Αρχικές τιμές. Οι συμφωνημένες τιμές παραμένουν στο προφίλ κάθε πελάτη.',
      )}
    </p>
    {#each p.services as s, i}<div class="spread line">
        <strong>{s.name}</strong><span class="muted">{s.minutes} min · {s.location}</span><strong
          class="push"
        >
          {money(s.fee)}
          {s.net ? 'net' : ''}
        </strong><button
          class="icon"
          aria-label="Edit"
          disabled={!ui.editable}
          onclick={() => ui.show('rate', { index: i, value: s })}
        >
          <Pencil />
        </button>
      </div>{/each}
  </section>
  <section class="card stack">
    <h2>{t('Backups & transfer', 'Sichern & übertragen', 'Αντίγραφα και μεταφορά')}</h2>
    {#if space.demo}<p>
        {t(
          'The temporary demo is erased when you leave it. Backups are available in your own practice.',
          'Die Demo wird beim Verlassen gelöscht. Sicherungen sind in deiner eigenen Praxis verfügbar.',
          'Η δοκιμή διαγράφεται όταν κλείσει. Τα αντίγραφα είναι διαθέσιμα στο γραφείο σας.',
        )}
      </p>
    {:else}
      <div class="row">
        <ShieldCheck />{t('Latest local snapshot', 'Letzte Sicherung', 'Τελευταίο αντίγραφο')} · {space.backup ||
          '—'}
      </div>
      <div class="soft path">{space.folder}</div>
      <p>
        {t(
          'Choose a second location such as a removable drive or an approved OneDrive folder. Only encrypted snapshots go there. Check sync separately.',
          'Wähle ein externes Laufwerk oder einen geeigneten OneDrive-Ordner für verschlüsselte Kopien. Synchronisierung separat prüfen.',
          'Επιλέξτε εξωτερικό δίσκο ή εγκεκριμένο φάκελο OneDrive για κρυπτογραφημένα αντίγραφα. Ελέγξτε τον συγχρονισμό χωριστά.',
        )}
      </p>
      <div class="row wrap">
        <button
          class="outline"
          disabled={!ui.editable || ui.busy}
          onclick={() => ui.update({ kind: 'folder' })}
        >
          <FolderOpen />{t('Change folder', 'Ziel ändern', 'Φάκελος')}
        </button>
        <button
          class="outline"
          disabled={!ui.editable || ui.busy}
          onclick={async () => {
            if (await ui.update({ kind: 'backup' }))
              ui.flash(t('Backup verified', 'Sicherung geprüft', 'Αντίγραφο ελεγμένο'));
          }}
        >
          <Download />{t('Back up now', 'Jetzt sichern', 'Αντίγραφο τώρα')}
        </button>
        <button class="outline" onclick={() => ui.show('restore')}>
          {t('Restore', 'Wiederherstellen', 'Επαναφορά')}
        </button>
        <button class="outline" disabled={!ui.editable} onclick={() => ui.show('move')}>
          <Laptop />{t('Move practice', 'Praxis übertragen', 'Μεταφορά')}
        </button>
      </div>
      <small>
        {t(
          'SessionLeaf locks after 15 minutes of inactivity.',
          'Automatische Sperre nach 15 Minuten.',
          'Αυτόματο κλείδωμα μετά από 15 λεπτά αδράνειας.',
        )}
      </small>
    {/if}
  </section>
</div>
