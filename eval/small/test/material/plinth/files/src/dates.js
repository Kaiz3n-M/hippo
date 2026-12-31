'use strict';

const DAY = 24 * 60 * 60 * 1000;

function toTime(iso) {
  const [year, month, day] = iso.split('-').map(Number);
  return Date.UTC(year, month - 1, day);
}

function fromTime(time) {
  return new Date(time).toISOString().slice(0, 10);
}

function addDays(iso, days) {
  return fromTime(toTime(iso) + days * DAY);
}

function daysBetween(from, to) {
  return Math.round((toTime(to) - toTime(from)) / DAY);
}

/* The same day some months later; the 31st falls back to the month's end. */
function addMonths(iso, months) {
  const [year, month, day] = iso.split('-').map(Number);
  const last = new Date(Date.UTC(year, month - 1 + months + 1, 0)).getUTCDate();
  return fromTime(Date.UTC(year, month - 1 + months, Math.min(day, last)));
}

module.exports = { addDays, addMonths, daysBetween };
