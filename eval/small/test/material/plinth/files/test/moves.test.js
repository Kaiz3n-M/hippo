'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { crewFor, planDay } = require('../src/transport');
const { nextNumber } = require('../src/catalogue');
const { dueNotices } = require('../src/notices');
const works = require('../data/works.json');
const borrowers = require('../data/borrowers.json');
const loans = require('../data/loans.json');

test('heavy works need the crane', () => {
  assert.deepStrictEqual(crewFor({ kg: 310 }), { handlers: 2, vehicle: 'crane truck' });
});

test('a day lists its stops', () => {
  const stops = planDay(loans, borrowers, '2027-01-29');
  assert.deepStrictEqual(stops.map((s) => [s.kind, s.work]), [['collect', 'PL-2022-001']]);
});

test('numbers continue within a year', () => {
  assert.strictEqual(nextNumber(works, 2020), 'PL-2020-004');
});

test('notices go out 45 days ahead', () => {
  assert.strictEqual(dueNotices(loans, '2027-01-01').length, 1);
});
