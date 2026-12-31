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

module.exports = { COLUMNS, buildReturn, toCsv };

function sessionLog(log, date) {
  const { sessionDate } = require('./catches');
  return log.filter((r) => sessionDate(r) === date).sort((a, b) => a.ring.localeCompare(b.ring));
}
module.exports.sessionLog = sessionLog;
