'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { nextDue, recordVisit } = require('../src/visits');
const customers = require('../data/customers.json');

test('next date follows the fuel', () => {
  assert.strictEqual(nextDue(customers[0], { fuel: 'wood' }, '2026-01-15'), '2026-07-15');
});

test('a date in the autumn rush is pulled back', () => {
  assert.strictEqual(nextDue(customers[3], { fuel: 'gas' }, '2026-11-04'), '2027-09-30');
});

test('nobody in leaves the date alone', () => {
  const after = recordVisit(customers[0], 'a1', { outcome: 'no-access', date: '2026-09-01' });
  assert.strictEqual(after.due, '2026-09-12');
});
