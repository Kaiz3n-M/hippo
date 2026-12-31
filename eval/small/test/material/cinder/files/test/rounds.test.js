'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { planDay, daySheet } = require('../src/rounds');
const { firstReminders } = require('../src/reminders');
const customers = require('../data/customers.json');

const visits = [
  { customerId: 'k04', window: 'any' },
  { customerId: 'k01', window: 'any' },
  { customerId: 'k02', window: 'morning' },
];

test('mornings first, then the driving order', () => {
  const plan = planDay(visits, '2026-09-08', customers);
  assert.deepStrictEqual(plan.visits.map((v) => v.customerId), ['k02', 'k01', 'k04']);
});

test('the sheet has a heading and a line per house', () => {
  const plan = planDay(visits, '2026-09-08', customers);
  assert.strictEqual(daySheet(plan, customers).length, 4);
});

test('booked households get no reminder', () => {
  const ids = firstReminders(customers, '2026-08-20').map((r) => r.customerId);
  assert.ok(!ids.includes('k03'));
  assert.ok(ids.includes('k01'));
});
