import test from 'node:test';
import assert from 'node:assert/strict';
import { periodTotals, recurring } from '../src/lib/report.ts';
import { rate } from '../src/lib/types.ts';

function ledger() {
  return {
    visits: [{ id: 'one', date: '2026-12-28', gross: 6000, vat: 0, kind: 'completed' }],
    payments: [{ id: 'receipt', date: '2027-01-05', amount: 6000, reversed: '' }],
    allocations: [{ visit: 'one', payment: 'receipt', date: '2027-01-05', amount: 6000 }],
    expenses: [],
  };
}

test('December session paid in January affects separate months and years', () => {
  const b = ledger();
  for (const period of ['2026-12', '2026']) {
    const s = periodTotals(b, period);
    assert.deepEqual([s.earned, s.received, s.outstanding, s.sessions], [6000, 0, 6000, 1]);
  }
  for (const period of ['2027-01', '2027']) {
    const s = periodTotals(b, period);
    assert.deepEqual([s.earned, s.received, s.outstanding, s.sessions], [0, 6000, 0, 0]);
  }
});

test('one transfer covers multiple visits, reversal acts only on its own date', () => {
  const b = ledger();
  b.visits.push({ ...b.visits[0], id: 'two' });
  b.payments[0].amount = 10000;
  b.payments[0].reversed = '2027-02-01';
  b.allocations.push({ ...b.allocations[0], visit: 'two', amount: 4000 });
  const jan = periodTotals(b, '2027-01'),
    feb = periodTotals(b, '2027-02');
  assert.deepEqual([jan.received, jan.outstanding], [10000, 2000]);
  assert.deepEqual([feb.received, feb.outstanding], [-10000, 12000]);
  assert.equal(periodTotals(b, '2027').received, 0);
});

test('credit is cash once, applied at a later date', () => {
  const b = ledger();
  b.payments[0].date = '2026-11-02';
  assert.equal(periodTotals(b, '2026-11').received, 6000);
  assert.equal(periodTotals(b, '2026-12').outstanding, 6000);
  assert.equal(periodTotals(b, '2027-01').received, 0);
  assert.equal(periodTotals(b, '2027-01').outstanding, 0);
});

test('cancelled visits and voided entries do not inflate session counts or averages', () => {
  const b = ledger();
  b.visits.push({ ...b.visits[0], id: 'two', kind: 'late', gross: 2000 });
  b.visits.push({ ...b.visits[0], id: 'three', void: true });
  const s = periodTotals(b, '2026');
  assert.deepEqual([s.earned, s.average, s.cancelled, s.sessions], [8000, 6000, 1, 1]);
});

test('recurring expense clamps to month end and only paid copies affect cash', () => {
  const b = ledger();
  b.expenses.push({
    id: 'rent',
    date: '2027-01-31',
    amount: 1500,
    paid: true,
    repeat: true,
    attachment: true,
    category: 'Business',
  });
  const [feb] = recurring(b, '2027-02');
  assert.equal(feb.date, '2027-02-28');
  assert.equal(feb.attachment, false);
  assert.equal(recurring(b, '2028-02')[0].date, '2028-02-29');
  b.expenses.push(feb);
  assert.deepEqual(recurring(b, '2027-02'), []);
  assert.equal(periodTotals(b, '2027-02').cash, 0);
  feb.paid = true;
  assert.equal(periodTotals(b, '2027-02').cash, -1500);
  assert.equal(periodTotals(b, '2027').cash, 3000);
});

test('a change in fee never modifies an earlier appointment', () => {
  const c = {
    rates: [
      { effective: '2027-01-01', fee: 7500 },
      { effective: '', fee: 6000 },
    ],
  };
  assert.equal(rate(c, '2026-12-31').fee, 6000);
  assert.equal(rate(c, '2027-01-01').fee, 7500);
});

test('unpriced clients and visits before a first agreement carry no suggested charge', () => {
  assert.equal(rate({ rates: [] }, '2026-03-01').fee, 0);
  assert.equal(rate({ rates: [{ effective: '2026-03-02', fee: 6000 }] }, '2026-03-01').fee, 0);
});
