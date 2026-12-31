'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { addDefect, closeDefect, applianceStatus } = require('../src/defects');

const finding = { applianceId: 'a1', code: 'CAP', severity: 'dangerous', date: '2026-04-01' };

test('a dangerous fault stops the appliance', () => {
  const register = addDefect([], finding);
  assert.strictEqual(applianceStatus(register, 'a1', '2026-04-02'), 'do-not-use');
});

test('a customer cannot close it', () => {
  const register = addDefect([], finding);
  assert.throws(() => closeDefect(register, 1, '2026-04-03', { role: 'customer' }));
});

test('an old at-risk fault stops the appliance too', () => {
  const register = addDefect([], { ...finding, severity: 'at-risk' });
  assert.strictEqual(applianceStatus(register, 'a1', '2026-04-02'), 'use-with-care');
  assert.strictEqual(applianceStatus(register, 'a1', '2026-08-01'), 'do-not-use');
});
