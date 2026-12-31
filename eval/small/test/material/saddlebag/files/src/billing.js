'use strict';

const { quote, money } = require('./price');

// `month` is written as 2026-03.
function invoice(customerId, jobs, month) {
  const lines = jobs
    .filter((j) => j.customer === customerId)
    .filter((j) => j.date.startsWith(month))
    .filter((j) => j.status === 'done')
    .sort((a, b) => a.date.localeCompare(b.date) || a.id.localeCompare(b.id))
    .map((j) => ({ job: j.id, date: j.date, amount: quote(j).total }));
  const total = money(lines.reduce((sum, l) => sum + l.amount, 0));
  return { customer: customerId, month, lines, total };
}

module.exports = { invoice };
