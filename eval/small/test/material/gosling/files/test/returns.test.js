'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { buildReturn, toCsv } = require('../src/returns');

const log = [
  { ring: 'AKX00101', species: 'ROBIN', type: 'N', date: '2026-04-11', time: '07:20', age: '5' },
  { ring: 'AKX00050', species: 'ROBIN', type: 'N', date: '2025-09-01', time: '08:00', age: '3' },
];

test('only the year asked for', () => {
  assert.strictEqual(buildReturn(log, [], 2026).length, 1);
});

test('csv has a header line', () => {
  const text = toCsv(buildReturn(log, [], 2026));
  assert.ok(text.startsWith('ring,species,date,age,type\n'));
});
