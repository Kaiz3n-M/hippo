'use strict';

const { quote, money } = require('./price');

function nextMonth(month) {
  const [y, m] = month.split('-').map(Number);
  return new Date(Date.UTC(y, m, 1)).toISOString().slice(0, 10);
}

// `month` is written as 2026-03.
function invoice(customerId, jobs, month) {
  const all = jobs
    .filter((j) => j.customer === customerId)
    .filter((j) => j.status === 'done' || (j.status === 'cancelled' && j.rider))
    .sort((a, b) => a.date.localeCompare(b.date) || a.id.localeCompare(b.id));
  const months = [...new Set(all.map((j) => j.date.slice(0, 7)).concat(month))].sort();
  let pending = 0;
  let waiting = [];
  for (const m of months) {
    const lines = all.filter((j) => j.date.startsWith(m)).map((j) => ({
      job: j.id, date: j.date, amount: j.status === 'done' ? quote(j).total : money(quote(j).total / 2),
    }));
    waiting = waiting.concat(lines);
    const sum = money(lines.reduce((s, l) => s + l.amount, 0));
    pending = money(pending + sum);
    if (pending < 15) { if (m === month) return { customer: customerId, month, issued: null, lines: [], total: 0 }; continue; }
    if (m === month) return { customer: customerId, month, issued: nextMonth(month), lines: waiting, total: pending };
    pending = 0;
    waiting = [];
  }
  return null;
}

module.exports = { invoice };
