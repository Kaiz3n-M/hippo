'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { loadChoir } = require('../src/library');
const { buildFolders, shortages, folderSlip } = require('../src/folders');

const choir = loadChoir();

test('every singer gets a folder, in seat order', () => {
  const folders = buildFolders(choir, '2027-03-13');
  assert.strictEqual(folders.length, choir.singers.length);
  assert.strictEqual(folders[0].singer, 'Ada Penrose');
});

test('shortages name the pieces that ran out', () => {
  const missing = shortages(buildFolders(choir, '2027-03-13'));
  assert.ok(missing.sleep.length > 0);
  assert.strictEqual(missing.lark, undefined);
});

test('the slip lists the pieces with numbers', () => {
  const [first] = buildFolders(choir, '2027-03-13');
  assert.match(folderSlip(first), /no\. 1/);
});

test('an unknown concert is refused', () => {
  assert.throws(() => buildFolders(choir, '1999-01-01'));
});
