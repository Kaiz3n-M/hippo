'use strict';

const { addMonths, daysBetween } = require('./dates');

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

function extendLoan(loan, newEnd, borrower, loans, today) {
  const problems = [];
  let end = newEnd;
  const month = Number(end.slice(5, 7));
  if (borrower.type === 'park' && (month === 12 || month <= 2)) {
    end = `${Number(end.slice(0, 4)) - (month === 12 ? 0 : 1)}-11-30`;
  }
  if (end <= loan.end) problems.push('the new end is not later');
  if (today > loan.end || loan.returnedOn) problems.push('the loan is over');
  if (daysBetween(today, loan.end) < 30) problems.push('asked too late');
  if ((loan.extensions || 0) >= 2) problems.push('already extended twice');
  const extended = { ...loan, end, extensions: (loan.extensions || 0) + 1 };
  problems.push(...validateLoan(extended, borrower));
  const others = loans.filter((other) => other !== loan);
  if (!isAvailable(others, loan.work, loan.start, end)) {
    problems.push('the work is promised to someone else');
  }
  return { problems, loan: problems.length ? null : extended };
}

module.exports = { validateLoan, loansOfWork, isAvailable, extendLoan };
