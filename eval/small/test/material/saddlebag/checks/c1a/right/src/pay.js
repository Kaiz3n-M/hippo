'use strict';

const { jobZone } = require('./zones');
const { money } = require('./price');

const DROP_FEE = { 1: 3.0, 2: 4.2, 3: 5.8 };

function dropFee(job) {
  return DROP_FEE[jobZone(job)];
}

// `jobs` are the week's jobs of all riders.
function weekPay(riderId, jobs) {
  const lines = jobs
    .filter((j) => j.rider === riderId && (j.status === 'done' || (j.status === 'failed' && j.failReason !== 'rider-problem')))
    .map((j) => ({ job: j.id, amount: j.status === 'done' || j.failReason === 'wrong-address' ? dropFee(j) : money(dropFee(j) * 0.6) }));
  const total = money(lines.reduce((sum, l) => sum + l.amount, 0));
  return { rider: riderId, lines, total };
}

module.exports = { weekPay, dropFee, DROP_FEE };
