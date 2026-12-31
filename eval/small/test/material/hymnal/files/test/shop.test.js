'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { loadChoir, usableCopies } = require('../src/library');
const { copiesToBuy, shoppingList } = require('../src/shop');

const choir = loadChoir();

test('torn and lost copies are not handed out', () => {
  const numbers = usableCopies(choir, 'lark').map((c) => c.number);
  assert.ok(!numbers.includes(4));
});

test('nothing to buy when the shelf is full', () => {
  assert.strictEqual(copiesToBuy(choir, 'lark'), 0);
});

test('borrowed music is not on the shopping list', () => {
  const ids = shoppingList(choir, '2027-03-13').map((row) => row.piece);
  assert.ok(ids.includes('sleep'));
  assert.ok(!ids.includes('glad'));
});
