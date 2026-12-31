'use strict';

const { weekday } = require('./dates');
const villages = require('../data/villages.json');

const MAX_VISITS = 7;
const MAX_FRIDAY = 6;

function villageRank(name) {
  const index = villages.indexOf(name);
  return index === -1 ? villages.length : index;
}

// visits: [{customerId, window: 'morning' | 'any'}]
function planDay(visits, day, customers) {
  const home = new Map(customers.map((c) => [c.id, c]));
  const late = (v) => (v.window === 'morning' ? 0 : 1);
  const ordered = [...visits].sort((a, b) => late(a) - late(b)
    || villageRank(home.get(a.customerId).village) - villageRank(home.get(b.customerId).village));
  const limit = weekday(day) === 5 ? MAX_FRIDAY : MAX_VISITS;
  return { day, visits: ordered.slice(0, limit), leftOver: ordered.slice(limit) };
}

// The sheet the sweep takes in the van, one string per line.
function daySheet(plan, customers) {
  const home = new Map(customers.map((c) => [c.id, c]));
  const lines = [`Round for ${plan.day} - ${plan.visits.length} visits`];
  plan.visits.forEach((visit, i) => {
    const c = home.get(visit.customerId);
    const fuels = c.appliances.map((a) => a.fuel).join(', ');
    const window = visit.window === 'morning' ? ' [morning]' : '';
    lines.push(`${i + 1}. ${c.title} ${c.name}, ${c.house} ${c.street}, ${c.village}${window}`);
    lines.push(`   Fuels: ${fuels}`);
    if (c.phone) lines.push(`   Phone: ${c.phone}`);
    if (c.access) lines.push(`   Access: ${c.access}`);
  });
  if (plan.leftOver.length) lines.push(`Not fitted in: ${plan.leftOver.length}`);
  return lines;
}

module.exports = { MAX_VISITS, MAX_FRIDAY, planDay, daySheet };
