import { localError } from './errors';
import { invoke } from '@tauri-apps/api/core';
import type { Bill, Book, Client, Visit, Workspace, Expense } from './types';
import { today, clone, client, rate, service, sum, details, byDate } from './types';
export type Page = 'today' | 'outstanding' | 'clients' | 'invoices' | 'finances' | 'settings';
export const send = <T = any>(cmd: object) => invoke<T>('dispatch', { cmd: clone(cmd) });
class Desk {
  ready = $state(false);
  exists = $state(false);
  lang = $state(localStorage.getItem('language') || 'en');
  date = $state(today());
  space = $state<Workspace | null>(null);
  busy = $state(false);
  error = $state('');
  notice = $state('');
  undo = $state('');
  modal = $state('');
  form = $state<any>({});
  page = $state<Page>('today');
  search = $state('');
  chosen = $state('');
  draftStatus = $state('');
  returnInvoice: object | null = null;
  token = '';
  timer: ReturnType<typeof setTimeout> | undefined;
  draftTimer: ReturnType<typeof setTimeout> | undefined;
  get book(): Book {
    return this.space!.book;
  }
  get practice() {
    return this.book.practice;
  }
  get locale() {
    return this.lang === 'el' ? 'el-GR' : this.lang === 'de' ? 'de-DE' : 'en-IE';
  }
  get visits() {
    return this.book.visits.filter((v) => !v.void);
  }
  get active() {
    return this.visits.filter((v) => this.due(v) > 0).sort(byDate);
  }
  get editable() {
    return this.space && !this.space.moved;
  }
  get draftable() {
    return details.includes(this.modal);
  }
  t = (en: string, de: string, el: string) => (this.lang === 'de' ? de : this.lang === 'el' ? el : en);
  message = (e: unknown) => localError(e, this.lang);
  money = (cents: number) =>
    new Intl.NumberFormat(this.locale, {
      style: 'currency',
      currency: 'EUR',
      minimumFractionDigits: cents % 100 ? 2 : 0,
      maximumFractionDigits: 2,
    }).format(cents / 100);
  fmt = (
    date: string,
    options: Intl.DateTimeFormatOptions = { day: 'numeric', month: 'short', year: 'numeric' },
  ) => (date ? new Date(date + 'T12:00:00').toLocaleDateString(this.locale, options) : '—');
  client = (id: string) => this.book.clients.find((c) => c.id === id)!;
  code = (c: Client) =>
    'C-' + String(this.book.clients.findIndex((x) => x.id === c.id) + 1).padStart(3, '0');
  due = (v: Visit) => this.book.balances[v.id] || 0;
  balance = (id: string) =>
    sum(
      this.active.filter((v) => v.client === id),
      this.due,
    );
  invoiceFor = (id: string) =>
    this.book.invoices.find((b) => !b.cancelled && b.lines.some((v) => v.id === id));
  owed = (bill: Bill) => sum(bill.lines, this.due);
  choose = (key: string) => {
    this.lang = key;
    localStorage.setItem('language', key);
  };
  label = (key: string) =>
    (
      ({
        completed: this.t('Completed', 'Durchgeführt', 'Ολοκληρώθηκε'),
        cancelled: this.t('Cancelled', 'Abgesagt', 'Ακυρώθηκε'),
        late: this.t('Late cancellation', 'Berechnete Absage', 'Χρεώσιμη ακύρωση'),
        'no-show': this.t('No-show', 'Nicht erschienen', 'Απουσία'),
        Transfer: this.t('Bank transfer', 'Überweisung', 'Τραπεζική μεταφορά'),
        Cash: this.t('Cash', 'Bar', 'Μετρητά'),
        Card: this.t('Card', 'Karte', 'Κάρτα'),
        Platform: this.t('Platform', 'Plattform', 'Πλατφόρμα'),
        Other: this.t('Other', 'Sonstiges', 'Άλλο'),
        Business: this.t('Business', 'Betrieblich', 'Επαγγελματικά'),
        Insurance: this.t('Insurance', 'Versicherung', 'Ασφάλιση'),
        Personal: this.t('Personal', 'Privat', 'Προσωπικά'),
        'Tax reserve': this.t('Tax reserve', 'Steuerrücklage', 'Αποθεματικό φόρου'),
        'Platform fee': this.t('Platform fee', 'Provision', 'Προμήθεια'),
        Private: this.t('Private', 'Privat', 'Ιδιώτης'),
        Referral: this.t('Referral', 'Empfehlung', 'Σύσταση'),
        Active: this.t('Active', 'Aktiv', 'Ενεργός'),
        Paused: this.t('Paused', 'Pausiert', 'Σε παύση'),
        Inactive: this.t('Inactive', 'Inaktiv', 'Ανενεργός'),
        Weekly: this.t('Weekly', 'Wöchentlich', 'Κάθε εβδομάδα'),
        Biweekly: this.t('Every two weeks', 'Alle zwei Wochen', 'Ανά δύο εβδομάδες'),
        Monthly: this.t('Monthly', 'Monatlich', 'Μηνιαία'),
        Irregular: this.t('Irregular', 'Unregelmäßig', 'Ακανόνιστα'),
        'Per session': this.t('Per session', 'Pro Sitzung', 'Ανά συνεδρία'),
      }) as Record<string, string>
    )[key] ?? key;
  flash(message: string, undo = '') {
    clearTimeout(this.timer);
    this.notice = message;
    this.undo = undo;
    this.timer = setTimeout(() => {
      this.notice = '';
      this.undo = '';
    }, 6000);
  }
  nav(page: Page) {
    this.error = '';
    this.search = '';
    this.chosen = '';
    this.page = page;
  }
  show(kind: string, data: any = {}) {
    if (this.modal === 'invoice' && (kind === 'settings' || kind === 'editClient')) {
      this.returnInvoice = clone(this.form);
    }
    this.error = '';
    this.form = clone(data);
    this.modal = kind;
    this.token = crypto.randomUUID();
  }
  finishEditor() {
    this.modal = '';
    this.form = {};
    if (this.returnInvoice) {
      const invoice = this.returnInvoice;
      this.returnInvoice = null;
      this.show('invoice', invoice);
    }
  }
  async close() {
    if (this.busy) return;
    this.error = '';
    if (this.draftable) {
      clearTimeout(this.draftTimer);
      await this.saveDraft({});
      if (!this.draftStatus && this.space) this.book.drafts = {};
    }
    this.finishEditor();
  }
  async saveDraft(data: object) {
    if (!this.editable) return;
    const rev = this.book.rev;
    try {
      await send({ kind: 'draft', rev, data });
      this.draftStatus = '';
    } catch (e) {
      this.draftStatus = this.message(e);
    }
  }
  watchDraft() {
    clearTimeout(this.draftTimer);
    if (this.space && this.draftable && this.editable) {
      const data = { kind: this.modal, data: clone(this.form) };
      this.draftTimer = setTimeout(() => this.saveDraft(data), 350);
    }
  }
  async start() {
    try {
      this.exists = (await send({ kind: 'start' })).exists;
    } catch (e) {
      this.error = this.message(e);
    } finally {
      this.ready = true;
    }
  }
  async update(cmd: any): Promise<Workspace | null> {
    if (this.busy) return null;
    this.busy = true;
    this.error = '';
    try {
      const data = await send<Workspace | null>(cmd);
      if (!data) return null;
      this.space = data;
      if (!data.demo) this.exists = true;
      return data;
    } catch (e) {
      this.error = this.message(e);
      return null;
    } finally {
      this.busy = false;
    }
  }
  async lock() {
    if (!this.space || this.busy) return;
    clearTimeout(this.draftTimer);
    if (this.draftable) await this.saveDraft({ kind: this.modal, data: this.form });
    this.busy = true;
    try {
      this.exists = (await send({ kind: 'lock' })).exists;
      this.space = null;
      this.nav('today');
      this.returnInvoice = null;
      this.modal = '';
      this.form = {};
      this.notice = '';
      this.date = today();
      this.draftStatus = '';
    } catch (e) {
      this.error = this.message(e);
    } finally {
      this.busy = false;
    }
  }
  async commit(cmd: any, notice: string, clear = true) {
    const clearDraft = clear && this.draftable;
    const result = await this.update({
      ...cmd,
      rev: this.book.rev,
      token: clear ? this.token : crypto.randomUUID(),
      clearDraft,
    });
    if (result) {
      if (clear) {
        clearTimeout(this.draftTimer);
        this.finishEditor();
        this.search = '';
        this.chosen = '';
      }
      this.flash(notice, cmd.kind === 'payment' && cmd.method !== 'credit' ? result.result : '');
    }
    return result;
  }
  async raw(cmd: any, notice: string) {
    if (this.busy) return;
    this.busy = true;
    this.error = '';
    try {
      const r = await send(cmd);
      if (r) this.flash(notice);
      return r;
    } catch (e) {
      this.error = this.message(e);
    } finally {
      this.busy = false;
    }
  }
  makeSession(c: Client, day = this.date) {
    return {
      kind: 'session',
      client: c.id,
      date: day,
      service: rate(c, day),
      rememberRate: c.rates.length === 0,
      chargeNoShow: false,
      status: 'completed',
    };
  }
  session(c: Client, v?: Visit) {
    this.show(
      'session',
      v
        ? {
            id: v.id,
            client: c.id,
            date: v.date,
            service: {
              name: v.service,
              minutes: v.minutes,
              location: v.location,
              fee: v.initial,
              net: v.net,
              exempt: v.tax === 'exempt',
              effective: '',
            },
            status: v.kind,
            chargeNoShow: v.kind === 'no-show' && v.gross > 0,
          }
        : this.makeSession(c),
    );
  }
  edit(c?: Client, name = '') {
    this.show('editClient', {
      client: c || client(name),
      rate: c ? rate(c, today()) : service(),
      changed: !c,
    });
  }
  async quick(c: Client) {
    const cmd = this.makeSession(c);
    if (!cmd.service.name || !cmd.service.fee) {
      this.session(c);
      return;
    }
    const ok = await this.commit(
      cmd,
      this.t('Session recorded', 'Sitzung erfasst', 'Η συνεδρία αποθηκεύτηκε'),
      false,
    );
    if (ok) {
      this.chosen = '';
      this.search = '';
    }
  }
  outstanding(id: string) {
    return this.active.filter((v) => v.client === id).reverse();
  }
  pay(c: Client, ids?: string[]) {
    ids ??= this.outstanding(c.id).map((v) => v.id);
    const amount = sum(
      this.active.filter((v) => ids.includes(v.id)),
      this.due,
    );
    this.show('payment', {
      client: c.id,
      ids,
      date: today(),
      amount,
      method: c.method || 'Transfer',
      advance: false,
    });
  }
  mark(v: Visit) {
    return this.commit(
      {
        kind: 'payment',
        client: v.client,
        date: today(),
        ids: [v.id],
        amount: this.due(v),
        method: this.client(v.client).method || 'Transfer',
      },
      this.t('Payment recorded', 'Zahlung erfasst', 'Καταχωρήθηκε πληρωμή'),
      false,
    );
  }
  async reverse(id: string, clear = false) {
    await this.commit(
      { kind: 'reverse', id },
      this.t('Payment reversed', 'Zahlung storniert', 'Η πληρωμή αντιλογίστηκε'),
      clear,
    );
  }
  eligible(cid: string) {
    return this.visits
      .filter((v) => v.client === cid && v.gross > 0 && !this.invoiceFor(v.id))
      .sort(byDate);
  }
  invoice(cid = '', ids?: string[]) {
    this.show('invoice', {
      client: cid,
      ids: ids ?? this.eligible(cid).map((v) => v.id),
      language: this.practice.language,
    });
  }
  expense(e?: Expense) {
    this.show(
      'expense',
      e ?? {
        id: '',
        title: '',
        amount: 0,
        date: today(),
        category: 'Business',
        paid: true,
        repeat: false,
        attachment: false,
        series: '',
      },
    );
  }
  pdf(id: string, cancel = false, open = false) {
    return this.raw(
      { kind: 'pdf', id, cancel, open },
      this.t('PDF saved', 'PDF gespeichert', 'Το PDF αποθηκεύτηκε'),
    );
  }
}
export const ui = new Desk();
export const t = ui.t;
export const money = ui.money;
export const fmt = ui.fmt;
