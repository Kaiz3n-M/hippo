'use strict';

const DAY = 24 * 60 * 60 * 1000;

function parse(iso) {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  if (!match) {
    throw new Error(`not a date: ${iso}`);
  }
  return new Date(Date.UTC(Number(match[1]), Number(match[2]) - 1, Number(match[3])));
}

function format(date) {
  return date.toISOString().slice(0, 10);
}

function addDays(iso, days) {
  return format(new Date(parse(iso).getTime() + days * DAY));
}

function addMonths(iso, months) {
  const from = parse(iso);
  const year = from.getUTCFullYear();
  const month = from.getUTCMonth() + months;
  const lastDay = new Date(Date.UTC(year, month + 1, 0)).getUTCDate();
  return format(new Date(Date.UTC(year, month, Math.min(from.getUTCDate(), lastDay))));
}

function daysBetween(from, to) {
  return Math.round((parse(to) - parse(from)) / DAY);
}

// 0 is Sunday, 6 is Saturday.
function weekday(iso) {
  return parse(iso).getUTCDay();
}

module.exports = { parse, format, addDays, addMonths, daysBetween, weekday };
