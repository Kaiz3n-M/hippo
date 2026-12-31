'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { pickRider } = require('../src/assign');
const { planRound } = require('../src/round');
const { jobText, LIMIT } = require('../src/message');

const rider = (id, extra) => ({
  id, bike: 'road', shiftEnd: 1080, idleSince: 500, carrying: [], ...extra,
});
const job = { id: 'j1', weightKg: 2, pickup: { x: 0.5, y: 0 }, drop: { x: 1, y: 0 } };

test('the rider who has waited longest gets the job', () => {
  const riders = [rider('ash'), rider('bo', { idleSince: 450 })];
  assert.strictEqual(pickRider(job, riders, 600), 'bo');
});

test('heavy parcels need a cargo bike', () => {
  const heavy = { ...job, weightKg: 12 };
  assert.strictEqual(pickRider(heavy, [rider('ash')], 600), null);
});

test('a round picks up before it drops', () => {
  assert.deepStrictEqual(planRound([job]).map((s) => s.type), ['pickup', 'drop']);
});

test('a long note is cut to one message', () => {
  const text = jobText({ id: 'j2', address: 'Flat 3, 8 Weir Lane', sender: 'Quill', note: 'x'.repeat(300) });
  assert.ok(text.length <= LIMIT);
  assert.ok(text.includes('Flat 3, 8 Weir Lane'));
});
