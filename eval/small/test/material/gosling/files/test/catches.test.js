'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { validateCatch, sessionDate } = require('../src/catches');

const robin = {
  ring: 'AKX00101', species: 'ROBIN', type: 'N', date: '2026-04-11', time: '07:20', age: '5', wing: 73, weight: 18,
};

test('a normal record is fine', () => {
  assert.deepStrictEqual(validateCatch(robin), { ok: true, errors: [] });
});

test('a missing ring is an error', () => {
  assert.strictEqual(validateCatch({ ...robin, ring: '' }).ok, false);
});

test('a petrel after midnight counts to the night before', () => {
  const petrel = { species: 'STOPE', date: '2026-07-15', time: '01:40' };
  assert.strictEqual(sessionDate(petrel), '2026-07-14');
});
