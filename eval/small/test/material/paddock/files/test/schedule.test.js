'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { endTime, arenaCapacity, arenaOpen } = require('../src/schedule');

test('a lesson is an hour', () => {
  assert.strictEqual(endTime({ start: '16:30' }), '17:30');
});

test('jumping takes fewer riders', () => {
  assert.strictEqual(arenaCapacity('outdoor', 'jumping'), 4);
});

test('frost closes only the open arena', () => {
  assert.strictEqual(arenaOpen('outdoor', -5), false);
  assert.strictEqual(arenaOpen('indoor', -5), true);
});
