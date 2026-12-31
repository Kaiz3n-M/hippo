'use strict';

function handlings(log, ring) {
  return log
    .filter((r) => r.ring === ring)
    .sort((a, b) => `${a.date} ${a.time}`.localeCompare(`${b.date} ${b.time}`));
}

function daysBetween(from, to) {
  return Math.round((Date.parse(to) - Date.parse(from)) / 86400000);
}

// One line for the notebook about a bird that is in the hand again.
function summary(log, ring) {
  const seen = handlings(log, ring);
  if (seen.length === 0) {
    return null;
  }
  const first = seen[0];
  const last = seen[seen.length - 1];
  return {
    ring,
    species: first.species,
    times: seen.length,
    firstDate: first.date,
    lastDate: last.date,
    span: daysBetween(first.date, last.date),
  };
}

function gaps(log, ring) {
  const seen = handlings(log, ring);
  return seen.slice(1).map((r, i) => daysBetween(seen[i].date, r.date));
}

module.exports = { gaps, handlings, daysBetween, summary };
