'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { createJob } = require('../src/jobs');
const { quote } = require('../src/price');
const { weekPay } = require('../src/pay');
const { invoice } = require('../src/billing');

const job = (extra) => createJob({
  id: 'j1', customer: 'quill', date: '2026-03-02',
  pickup: { x: 0, y: 0 }, drop: { x: 1, y: 0 }, ...extra,
});

test('a short plain job costs the zone 1 base', () => {
  assert.strictEqual(quote(job()).total, 4.5);
});

test('heavy and timed jobs cost more', () => {
  assert.strictEqual(quote(job({ weightKg: 10, dueBy: 600 })).total, 10);
});

test('a delivered job is paid and billed', () => {
  const done = job({ status: 'done', rider: 'ash' });
  assert.strictEqual(weekPay('ash', [done]).total, 3);
  assert.strictEqual(invoice('quill', [done], '2026-03').total, 4.5);
});
