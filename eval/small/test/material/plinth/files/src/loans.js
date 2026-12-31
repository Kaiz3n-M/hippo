'use strict';

const { addMonths } = require('./dates');

const MIN_MONTHS = 3;
const MAX_MONTHS = { office: 24, park: 12 };

/* Problems with a requested loan, an empty list when there is none. */
function validateLoan(loan, borrower) {
  const problems = [];
  if (loan.end <= loan.start) {
    return ['the loan ends before it starts'];
  }
  if (loan.end < addMonths(loan.start, MIN_MONTHS)) {
    problems.push(`shorter than ${MIN_MONTHS} months`);
  }
  const longest = MAX_MONTHS[borrower.type];
  if (loan.end > addMonths(loan.start, longest)) {
    problems.push(`longer than ${longest} months`);
  }
  return problems;
}

function loansOfWork(loans, workId) {
  return loans
    .filter((loan) => loan.work === workId)
    .sort((a, b) => a.start.localeCompare(b.start));
}

/* Whether the work is free on every day from `start` to `end`. */
function isAvailable(loans, workId, start, end) {
  return loansOfWork(loans, workId).every(
    (loan) => end < loan.start || start > loan.end
  );
}

module.exports = { validateLoan, loansOfWork, isAvailable };
