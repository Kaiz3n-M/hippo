'use strict';

const test = require('node:test');
const assert = require('node:assert');
const rings = require('../src/rings');

const box = () => rings.addString([], {
  prefix: 'AKX', size: 'A', first: 101, last: 110, received: '2026-03-02',
});

test('the first ring of a new string is handed out', () => {
  assert.strictEqual(rings.nextRing(box(), 'A'), 'AKX00101');
});

test('used and spoiled rings are not free', () => {
  let stock = rings.useRing(box(), 'AKX00101');
  stock = rings.spoilRing(stock, 'AKX00102');
  assert.strictEqual(rings.remaining(stock, 'A'), 8);
  assert.deepStrictEqual(rings.spoiledRings(stock), ['AKX00102']);
});

test('a ring cannot go twice', () => {
  const stock = rings.useRing(box(), 'AKX00101');
  assert.throws(() => rings.useRing(stock, 'AKX00101'));
});
