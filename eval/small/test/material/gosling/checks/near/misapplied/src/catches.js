'use strict';

const { species } = require('./species');

const TYPES = ['N', 'R', 'C'];

function outside(value, [low, high]) {
  return value < low || value > high;
}

// Returns { ok, errors }. A record with errors is not stored.
function validateCatch(record) {
  const errors = [];
  if (!record.ring) errors.push('no ring');
  if (!TYPES.includes(record.type)) errors.push('unknown type');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(record.date || '')) errors.push('bad date');
  const kind = species(record.species);
  if (record.wing !== undefined && outside(record.wing, kind.wing)) {
    errors.push('wing out of range');
  }
  if (record.weight !== undefined && outside(record.weight, kind.weight)) {
    errors.push('weight out of range');
  }
  return { ok: errors.length === 0, errors };
}

function addCatch(log, record) {
  const result = validateCatch(record);
  if (!result.ok) {
    throw new Error(result.errors.join(', '));
  }
  return [...log, { ...record }];
}

function previousDay(date) {
  const day = new Date(`${date}T00:00:00Z`);
  day.setUTCDate(day.getUTCDate() - 1);
  return day.toISOString().slice(0, 10);
}

// Petrels are lured in at night, so one night stays under one date.
function sessionDate(record) {
  if (record.species === 'STOPE' && record.time < '12:00') {
    return previousDay(record.date);
  }
  return record.date;
}

function totalsBySpecies(log, date) {
  const totals = {};
  for (const record of log) {
    if (sessionDate(record) !== date) continue;
    totals[record.species] = (totals[record.species] || 0) + 1;
  }
  return totals;
}

function blackcapDates(log, date) {
  return log
    .filter((r) => r.species === 'BLACP' && r.date === date)
    .map((r) => ({ ring: r.ring, time: r.time, filedUnder: r.time < '12:00' ? previousDay(r.date) : r.date }));
}

module.exports = { blackcapDates, validateCatch, addCatch, sessionDate, totalsBySpecies };
