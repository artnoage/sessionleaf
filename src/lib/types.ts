export interface Service {
  name: string;
  fee: number;
  minutes: number;
  location: string;
  net: boolean;
  exempt: boolean;
  effective: string;
}
export interface Client {
  id: string;
  name: string;
  recipient: string;
  address: string;
  email: string;
  phone: string;
  status: string;
  source: string;
  frequency: string;
  billing: string;
  method: string;
  rates: Service[];
  domestic: boolean;
}
export interface Visit {
  id: string;
  client: string;
  date: string;
  service: string;
  minutes: number;
  location: string;
  kind: string;
  gross: number;
  vat: number;
  rate: number;
  tax: string;
  source: string;
  initial: number;
  net: boolean;
  void: boolean;
}
export interface Payment {
  id: string;
  client: string;
  date: string;
  amount: number;
  method: string;
  reversed: string;
}
export interface Allocation {
  payment: string;
  visit: string;
  date: string;
  amount: number;
}
export interface Bill {
  id: string;
  client: string;
  number: string;
  issued: string;
  due: string;
  language: string;
  issuer: string;
  from_address: string;
  recipient: string;
  address: string;
  tax_id: string;
  iban: string;
  email: string;
  footer: string;
  lines: Visit[];
  gross: number;
  vat: number;
  paid: number;
  cancelled: string;
  correction: string;
  review_tax: boolean;
  rule_reference: string;
}
export interface Expense {
  id: string;
  date: string;
  title: string;
  amount: number;
  category: string;
  paid: boolean;
  repeat: boolean;
  attachment: boolean;
  series: string;
}
export interface Practice {
  name: string;
  address: string;
  email: string;
  iban: string;
  tax_id: string;
  prefix: string;
  next: number;
  days: number;
  language: string;
  footer: string;
  tax: string;
  change: string;
  next_tax: string;
  vat: number;
  started: string;
  cutoff: string;
  opening: number;
  previous: number;
  prior_limit: number;
  current_limit: number;
  first_limit: number;
  warning: number;
  rule_year: number;
  rule_note: string;
  services: Service[];
  goal: number;
}
export interface Book {
  rev: number;
  practice: Practice;
  clients: Client[];
  visits: Visit[];
  payments: Payment[];
  allocations: Allocation[];
  invoices: Bill[];
  expenses: Expense[];
  drafts: { kind?: string; data?: any };
  balances: Record<string, number>;
  credits: Record<string, number>;
  tax_info: {
    received: number;
    prior: number;
    limit: number;
    warning: boolean;
    priorCrossed: boolean;
    crossed: boolean;
    nextYear: boolean;
  };
}
export interface Workspace {
  book: Book;
  demo: boolean;
  moved: boolean;
  backup: string;
  folder: string;
  warning: string;
  result: string;
  recovery: string;
}
export const service = (): Service => ({
  name: '',
  fee: 0,
  minutes: 50,
  location: '',
  net: false,
  exempt: false,
  effective: '',
});
export const client = (name = ''): Client => ({
  id: '',
  name,
  recipient: '',
  address: '',
  email: '',
  phone: '',
  status: 'Active',
  source: 'Private',
  frequency: 'Weekly',
  billing: 'Per session',
  method: 'Transfer',
  rates: [],
  domestic: true,
});
export const local = (d: Date) =>
  [
    d.getFullYear(),
    String(d.getMonth() + 1).padStart(2, '0'),
    String(d.getDate()).padStart(2, '0'),
  ].join('-');
export const today = () => local(new Date());
export const day = (date: string, n: number) => {
  const d = new Date(date + 'T12:00:00');
  d.setDate(d.getDate() + n);
  return local(d);
};
export const monthly = (date: string, n: number) => {
  const d = new Date(date.slice(0, 7) + '-01T12:00:00');
  d.setMonth(d.getMonth() + n);
  return local(d).slice(0, 7);
};
export const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v));
export const sum = <T>(items: T[], value: (item: T) => number) =>
  items.reduce((a, t) => a + value(t), 0);
export const initials = (s: string) =>
  s
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((p) => p[0] ?? '')
    .join('')
    .toUpperCase();
export const shade = (s: string) => [...s].reduce((a, c) => a + c.charCodeAt(0), 0) % 5;
export const match = (s: string, q: string) =>
  s.toLocaleLowerCase().includes(q.trim().toLocaleLowerCase());
export function rate(c: Client, date: string) {
  const r = c.rates
    .filter((s) => s.effective <= date)
    .sort((a, b) => a.effective.localeCompare(b.effective));
  return clone(r.at(-1) ?? service());
}
export const prior = (a: string, b: string) => (a > b ? 1 : a < b ? -1 : 0);
export const byDate = (a: { date: string }, b: { date: string }) => prior(b.date, a.date);
export const methods = ['Transfer', 'Cash', 'Platform', 'Card', 'Other'];
export const statuses = ['completed', 'cancelled', 'late', 'no-show'];
export const categories = ['Business', 'Platform fee', 'Insurance', 'Personal', 'Tax reserve'];
export const details = ['session', 'editClient', 'invoice', 'payment', 'expense', 'settings', 'rate'];
