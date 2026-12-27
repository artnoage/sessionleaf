import type { Book, Expense, Visit } from './types.ts';
import { monthly, sum } from './types.ts';
export function periodTotals(book: Book, period: string) {
  const end = period.length === 4 ? String(Number(period) + 1) + '-01-01' : monthly(period, 1) + '-01';
  const visits = book.visits.filter((v) => !v.void && v.date < end);
  const items = visits.filter((v) => v.date.startsWith(period));
  const receipts = book.payments.filter((p) => p.date < end && (!p.reversed || p.reversed >= end));
  const paid = new Set(receipts.map((p) => p.id));
  const billed = new Set(visits.map((v) => v.id));
  const applied = sum(
    book.allocations.filter((a) => a.date < end && paid.has(a.payment) && billed.has(a.visit)),
    (a) => a.amount,
  );
  const earned = sum(items, (v) => v.gross),
    vat = sum(items, (v) => v.vat);
  const received = sum(
    book.payments,
    (p) => (p.date.startsWith(period) ? p.amount : 0) - (p.reversed.startsWith(period) ? p.amount : 0),
  );
  const outstanding = sum(visits, (v) => v.gross) - applied;
  const costs = book.expenses.filter((e) => e.date.startsWith(period) && e.paid);
  const business = sum(
    costs.filter((e) => ['Business', 'Platform fee'].includes(e.category)),
    (e) => e.amount,
  );
  const expenses = sum(costs, (e) => e.amount);
  const completed = items.filter((v) => v.kind === 'completed');
  const sessions = completed.length;
  const average = sessions ? Math.round(sum(completed, (v) => v.gross) / sessions) : 0;
  return {
    earned,
    received,
    outstanding,
    vat,
    business,
    expenses,
    cash: received - expenses,
    sessions,
    average,
    cancelled: items.length - sessions,
    items,
  };
}
export function recurring(book: Book, month: string) {
  return book.expenses
    .filter(
      (e) =>
        e.repeat &&
        e.date.slice(0, 7) < month &&
        !book.expenses.some((x) => x.series === e.id && x.date.startsWith(month)),
    )
    .map((e) => {
      const last = new Date(monthly(month, 1) + '-01T12:00:00');
      last.setDate(0);
      const date =
        month + '-' + String(Math.min(last.getDate(), Number(e.date.slice(8)))).padStart(2, '0');
      return {
        ...e,
        id: '',
        series: e.id,
        paid: false,
        date,
        repeat: false,
        attachment: false,
      } as Expense;
    });
}
export function breakdown(visits: Visit[], by: 'service' | 'source' | 'location') {
  const totals = new Map<string, number>();
  for (const v of visits) totals.set(v[by] || '—', (totals.get(v[by] || '—') || 0) + v.gross);
  return [...totals].sort((a, b) => b[1] - a[1]);
}
