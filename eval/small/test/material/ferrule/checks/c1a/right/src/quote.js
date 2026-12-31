'use strict';

const prices = require('../data/prices.json');

const FULL_LABOUR_RIBS = 2;
const REFRAME_ABOVE_RIBS = 5;

function money(value) {
  return Math.round(value * 100) / 100;
}

function labourFor(code, qty, hours, rate) {
  if (code !== 'rib') return qty * hours * rate;
  const full = Math.min(qty, FULL_LABOUR_RIBS);
  const reduced = qty - full;
  return (full + reduced / 2) * hours * rate;
}

// job: { repairs: [{ code, qty }], cloth: 'silk' (only with a canopy) }
// customer: { name, account }, the account only for trade customers
function quote(job, customer = {}, table = prices) {
  const lines = [];
  let labour = 0;
  let parts = 0;
  let reframe = false;
  for (const { code, qty = 1 } of job.repairs) {
    const repair = table.repairs[code];
    if (!repair) throw new Error(`unknown repair: ${code}`);
    let part = repair.part * qty;
    if (code === 'canopy') {
      const cloth = table.cloth[job.cloth];
      if (cloth === undefined) throw new Error(`unknown cloth: ${job.cloth}`);
      part = cloth * qty;
    }
    if (code === 'rib' && qty > REFRAME_ABOVE_RIBS) reframe = true;
    const work = labourFor(code, qty, repair.hours, table.labourPerHour);
    lines.push({ code, qty, label: repair.label, labour: money(work), parts: money(part) });
    labour += work;
    parts += part;
  }
  const account = table.accounts[customer.account];
  if (account) labour *= 1 - account.labourDiscount;
  return {
    lines,
    labour: money(labour),
    parts: money(parts),
    total: money(labour + parts),
    reframe,
  };
}

function upFront(job, customer = {}) {
  const { total, parts } = quote(job, customer);
  const deposit = money(job.cloth === 'silk' && job.repairs.some((r) => r.code === 'canopy')
    ? Math.max(total > 40 ? Math.ceil(total / 15) * 5 : 0, prices.cloth.silk)
    : (total > 40 ? Math.ceil(total / 15) * 5 : 0));
  return { total, deposit, balance: money(total - deposit) };
}

module.exports = { quote, money, upFront };
