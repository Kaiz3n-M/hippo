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
  const lines = works.map((work) => ({
    work: work.id,
    rent: cents((work.value * RENT_PER_YEAR) / 12),
    insurance: borrower.ownInsurance
      ? 0
      : cents((work.value * INSURANCE_PER_YEAR) / 12),
  }));
  const total = cents(
    lines.reduce((sum, line) => sum + line.rent + line.insurance, 0)
  );
  return { lines, total };
}

function quoteSelection(borrower, works) {
  return quote(borrower, works);
}

module.exports = { quote, quoteSelection, cents };
