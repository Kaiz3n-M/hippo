'use strict';

const RENT_PER_YEAR = 0.06;
const INSURANCE_PER_YEAR = 0.012;

function cents(amount) {
  return Math.round(amount * 100) / 100;
}

/*
 * The monthly quote for the works one borrower takes.
 * Returns { lines: [{ work, rent, insurance }], total }.
 */
function quote(borrower, works) {
  const dearest = works.reduce((a, b) => (b.value > a.value ? b : a), works[0]);
  const lines = works.map((work) => {
    const reduced = work !== dearest;
    let rent = cents((work.value * RENT_PER_YEAR) / 12);
    let insurance = borrower.ownInsurance
      ? 0
      : cents((work.value * INSURANCE_PER_YEAR) / 12);
    if (reduced) {
      rent = Math.floor((rent * 0.75) / 5) * 5;
      insurance = cents(insurance * 0.75);
    }
    return { work: work.id, rent, insurance };
  });
  const total = cents(
    lines.reduce((sum, line) => sum + line.rent + line.insurance, 0)
  );
  return { lines, total };
}

const quoteSelection = (borrower, works) => quote(borrower, works);

module.exports = { quote, quoteSelection, cents };
