'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { quote } = require('../src/quote');
const { stickCutLength, ferruleFor } = require('../src/fit');

test('two ribs are full labour, parts added', () => {
  const result = quote({ repairs: [{ code: 'rib', qty: 2 }] });
  assert.strictEqual(result.labour, 36);
  assert.strictEqual(result.total, 44);
});

test('the third rib is half labour', () => {
  assert.strictEqual(quote({ repairs: [{ code: 'rib', qty: 3 }] }).labour, 45);
});

test('the hotel account gets its labour discount', () => {
  const job = { repairs: [{ code: 'shaft' }] };
  assert.strictEqual(quote(job, { account: 'marlow-court' }).total, 32.6);
});

test('stick length and ferrule', () => {
  assert.strictEqual(stickCutLength(86.3), 85);
  assert.deepStrictEqual(ferruleFor(20), { size: 22, shimMm: 2 });
});
