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

module.exports = { crewFor, planDay };
