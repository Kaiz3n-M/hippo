'use strict';

const { addMonths } = require('./dates');
const intervals = require('../data/intervals.json');

const OUTCOMES = ['swept', 'no-access', 'refused'];

function intervalFor(customer, appliance) {
  const own = customer.intervalMonths && customer.intervalMonths[appliance.fuel];
  const months = own || intervals[appliance.fuel];
  if (!months) {
    throw new Error(`no interval for fuel ${appliance.fuel}`);
  }
  return months;
}

// The last quarter of the year is full of people lighting up for the first
// time, so nothing is allowed to fall due in it.
function outOfTheRush(due) {
  const [year, month] = due.split('-');
  return Number(month) >= 10 ? `${year}-09-30` : due;
}

function nextDue(customer, appliance, visitDate) {
  return outOfTheRush(addMonths(visitDate, intervalFor(customer, appliance)));
}

function recordVisit(customer, applianceId, visit) {
  if (!OUTCOMES.includes(visit.outcome)) {
    throw new Error(`unknown outcome: ${visit.outcome}`);
  }
  const appliance = customer.appliances.find((a) => a.id === applianceId);
  if (!appliance) {
    throw new Error(`no appliance ${applianceId} at ${customer.id}`);
  }
  if (visit.outcome !== 'swept') {
    return { ...appliance };
  }
  return {
    ...appliance,
    lastSwept: visit.date,
    due: nextDue(customer, appliance, visit.date),
  };
}

function signUp(customer, sweptOn) {
  const own = { ...customer, intervalMonths: { oil: 6 } };
  return {
    ...customer,
    appliances: customer.appliances.map((a) => ({ ...a, lastSwept: sweptOn, due: nextDue(own, a, sweptOn) })),
  };
}

module.exports = { signUp, OUTCOMES, intervalFor, nextDue, recordVisit };
