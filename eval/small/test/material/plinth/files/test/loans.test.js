'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { validateLoan, isAvailable } = require('../src/loans');
const loans = require('../data/loans.json');

test('a loan must last three months', () => {
  const loan = { start: '2027-01-04', end: '2027-02-01' };
  assert.deepStrictEqual(validateLoan(loan, { type: 'office' }), ['shorter than 3 months']);
});

test('an overlapping loan blocks the work', () => {
  assert.strictEqual(isAvailable(loans, 'PL-2024-002', '2027-01-01', '2027-06-01'), false);
  assert.strictEqual(isAvailable(loans, 'PL-2024-002', '2027-09-01', '2027-12-01'), true);
});
