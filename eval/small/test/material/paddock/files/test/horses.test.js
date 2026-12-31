'use strict';

const test = require('node:test');
const assert = require('node:assert');
const horses = require('../src/horses');

test('a heavy rider is too much for a small horse', () => {
  assert.strictEqual(horses.canCarry(horses.findHorse('Tansy'), 70), false);
});

test('no jumping in the week after the vet', () => {
  const juno = horses.clearedByVet(horses.findHorse('Juno'), '2026-05-01');
  const lesson = { kind: 'jumping', date: '2026-05-04', start: '10:00' };
  assert.strictEqual(horses.canTake(juno, lesson, []), false);
});

test('beginners are offered beginner horses', () => {
  const lesson = { kind: 'group', date: '2026-05-04', start: '10:00' };
  const names = horses.suggestHorses({ level: 'beginner', weight: 50 }, lesson, []);
  assert.ok(names.includes('Bramble'));
  assert.ok(!names.includes('Rook'));
});
