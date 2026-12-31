'use strict';

const TWO_HANDLERS_ABOVE_KG = 80;
const CRANE_ABOVE_KG = 250;

function crewFor(work) {
  return {
    handlers: work.kg > TWO_HANDLERS_ABOVE_KG ? 2 : 1,
    vehicle: work.kg > CRANE_ABOVE_KG ? 'crane truck' : 'van',
  };
}

/*
 * The stops of one day: a delivery for each loan that starts then and a
 * collection for each loan that ends then.
 */
function planDay(loans, borrowers, date) {
  const stops = [];
  for (const loan of loans) {
    const borrower = borrowers.find((b) => b.id === loan.borrower);
    for (const [kind, day] of [['deliver', loan.start], ['collect', loan.end]]) {
      if (day === date) {
        stops.push({
          kind,
          work: loan.work,
          borrower: borrower.id,
          postcode: borrower.postcode,
        });
      }
    }
  }
  return stops.sort((a, b) => a.postcode.localeCompare(b.postcode));
}

function movingDay(loans, borrowers, works, date) {
  const stops = new Map();
  for (const step of planDay(loans, borrowers, date)) {
    const key = `${step.kind} ${step.borrower}`;
    if (!stops.has(key)) {
      stops.set(key, { kind: step.kind, borrower: step.borrower, postcode: step.postcode, works: [], handlers: 1, vehicle: 'van' });
    }
    const stop = stops.get(key);
    const crew = crewFor(works.find((w) => w.id === step.work));
    stop.works.push(step.work);
    stop.handlers = Math.max(stop.handlers, crew.handlers);
    if (crew.vehicle !== 'van') stop.vehicle = crew.vehicle;
  }
  const type = (stop) => borrowers.find((b) => b.id === stop.borrower).type;
  const all = [...stops.values()].sort((a, b) => (a.kind === 'deliver') - (b.kind === 'deliver') ||
    (type(a) === 'office') - (type(b) === 'office') ||
    a.postcode.localeCompare(b.postcode));
  const today = all.slice(0, 4);
  today.carriedOver = all.slice(4);
  return today;
}

module.exports = { crewFor, planDay, movingDay };
