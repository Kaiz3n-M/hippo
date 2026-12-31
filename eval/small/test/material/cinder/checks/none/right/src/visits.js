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

function dueBetween(customers, from, to) {
  return customers
    .flatMap((c) => c.appliances.map((a) => ({ customerId: c.id, applianceId: a.id, due: a.due })))
    .filter((x) => x.due && x.due >= from && x.due <= to)
    .sort((a, b) => a.due.localeCompare(b.due));
}

module.exports = { dueBetween, OUTCOMES, intervalFor, nextDue, recordVisit };
