'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { quote } = require('../src/fees');
const { assessReturn } = require('../src/condition');

const work = { id: 'PL-2024-002', value: 6000 };

test('a single work pays rent and insurance', () => {
  assert.strictEqual(quote({}, [work]).total, 36);
});

test('a borrower with own insurance has no insurance line', () => {
  assert.strictEqual(quote({ ownInsurance: true }, [work]).total, 30);
});

test('surface marks cost an office, not a park', () => {
  assert.strictEqual(assessReturn({ type: 'office' }, 1).charge, 60);
  assert.strictEqual(assessReturn({ type: 'park' }, 1).charge, 0);
});
