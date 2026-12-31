'use strict';

const { sessionDate } = require('./catches');

const COLUMNS = ['ring', 'species', 'date', 'age', 'type'];

function inYear(record, year) {
  return sessionDate(record).startsWith(`${year}-`);
}

function toRow(record) {
  return {
    ring: record.ring,
    species: record.species,
    date: sessionDate(record),
    age: record.age,
    type: record.type,
  };
}

// The rows of the return: the birds given a new ring in the year.
// stock is the ring book as kept by rings.js.
function buildReturn(log, stock, year) {
  return log
    .filter((r) => r.type === 'N' && inYear(r, year))
    .map(toRow)
    .sort((a, b) => a.date.localeCompare(b.date));
}

function toCsv(rows) {
  const lines = rows.map((row) => COLUMNS.map((c) => row[c] ?? '').join(','));
  return [COLUMNS.join(','), ...lines].join('\n') + '\n';
}

const { handlings, daysBetween } = require('./history');
const { spoiledRings } = require('./rings');

function counts(log, r) {
  if (r.type === 'N') return true;
  if (r.type === 'C') return true;
  const before = handlings(log, r.ring).filter((h) => `${h.date} ${h.time}` < `${r.date} ${r.time}`);
  return before.length > 0 && daysBetween(before[before.length - 1].date, r.date) >= 90;
}

function returnFile(log, stock, year) {
  const rows = log.filter((r) => inYear(r, year) && counts(log, r)).map(toRow);
  for (const ring of spoiledRings(stock)) rows.push({ ring, species: 'ZZZZZ', date: '' });
  rows.sort((a, b) => a.ring.localeCompare(b.ring));
  return toCsv(rows);
}

module.exports = { returnFile, COLUMNS, buildReturn, toCsv };
