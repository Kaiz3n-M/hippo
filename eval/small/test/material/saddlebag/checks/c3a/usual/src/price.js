'use strict';

const { jobZone } = require('./zones');

const BASE = { 1: 4.5, 2: 6.5, 3: 9.0 };
const HEAVY_OVER_KG = 8;
const HEAVY_FEE = 3.0;
const RUSH_FEE = 2.5;

const money = (n) => Math.round(n * 100) / 100;

function quote(job) {
  const lines = [{ label: 'zone ' + jobZone(job), amount: BASE[jobZone(job)] }];
  if (job.weightKg > HEAVY_OVER_KG) {
    lines.push({ label: 'heavy', amount: HEAVY_FEE });
  }
  if (job.dueBy) {
    lines.push({ label: 'timed', amount: RUSH_FEE });
  }
  const waits = job.waits || {};
  const waited = [waits.pickup, waits.drop].reduce((s, m) => s + Math.max(0, (m || 0) - 5), 0);
  if (waited > 0) {
    lines.push({ label: 'waiting', amount: money(waited * 0.3) });
  }
  const total = money(lines.reduce((sum, l) => sum + l.amount, 0));
  return { job: job.id, lines, total };
}

module.exports = { quote, money, BASE, HEAVY_OVER_KG };
