'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { dueDate, overdue } = require('../src/loans');

test('an ordinary loan runs four weeks', () => {
  const loan = { lender: 'Weston Choral', arrived: '2027-01-04' };
  assert.strictEqual(dueDate(loan), '2027-02-01');
});

test('the cathedral set comes back sooner', () => {
  const loan = { lender: 'St Aldhelm Cathedral', arrived: '2027-01-04' };
  assert.strictEqual(dueDate(loan), '2027-01-18');
});

test('returned sets are never overdue', () => {
  const loans = [{ lender: 'Weston Choral', arrived: '2027-01-04', returned: true }];
  assert.deepStrictEqual(overdue(loans, '2027-06-01'), []);
});
