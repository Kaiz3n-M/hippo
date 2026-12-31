'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { openTicket, moveTo } = require('../src/tickets');
const { waiting } = require('../src/messages');
const { reorderList } = require('../src/parts');

test('numbers restart with the year', () => {
  const old = openTicket([], 'umbrella', { name: 'A' }, '2025-12-30');
  const fresh = openTicket([old], 'cane', { name: 'B' }, '2026-01-03');
  assert.strictEqual(fresh.id, 'F-26-001');
});

test('finished jobs are waiting', () => {
  const ticket = moveTo(openTicket([], 'cane', { name: 'B' }, '2026-03-03'), 'ready', '2026-03-05');
  assert.deepStrictEqual(waiting([ticket], '2026-03-10'), [{ id: 'F-26-001', name: 'B', days: 5 }]);
});

test('low stock is listed', () => {
  const list = reorderList([{ id: 'x', supplier: 's', have: 1, min: 3 }]);
  assert.strictEqual(list[0].qty, 2);
});
