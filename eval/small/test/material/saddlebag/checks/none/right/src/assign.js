'use strict';

const { jobZone } = require('./zones');
const { HEAVY_OVER_KG } = require('./price');
const customers = require('../data/customers.json');

const LATE_SHIFT_MINUTES = 30;
const DEFAULT_STACK = 3;

function customerOf(job) {
  return customers.find((c) => c.id === job.customer) || null;
}

// May this job join what the rider already carries?
function canStack(rider, job) {
  const carried = rider.carrying || [];
  if (carried.length === 0) return true;
  const all = carried.concat(job);
  return all.every((j) => {
    const c = customerOf(j);
    if (c && c.solo) return false;
    return all.length <= (c ? c.maxStack : DEFAULT_STACK);
  });
}

function canTake(rider, job, now) {
  if (job.weightKg > HEAVY_OVER_KG && rider.bike !== 'cargo') return false;
  if (jobZone(job) === 3 && rider.shiftEnd - now < LATE_SHIFT_MINUTES) return false;
  return canStack(rider, job);
}

// `now`, `shiftEnd` and `idleSince` are minutes after midnight.
function rankRiders(job, riders, now) {
  return riders
    .filter((r) => canTake(r, job, now))
    .sort((a, b) => a.idleSince - b.idleSince || a.id.localeCompare(b.id))
    .map((r) => r.id);
}

function pickRider(job, riders, now) {
  return rankRiders(job, riders, now)[0] || null;
}

module.exports = { pickRider, canTake, canStack, rankRiders };
