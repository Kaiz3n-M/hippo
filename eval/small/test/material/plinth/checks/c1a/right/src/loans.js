'use strict';

const { addDays, addMonths } = require('./dates');
const borrowers = require('../data/borrowers.json');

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
    (loan) => end < loan.start || start >= freeFrom(loan)
  );
}

/* The first day on which the work may leave again after `loan`. */
function freeFrom(loan) {
  const borrower = borrowers.find((b) => b.id === loan.borrower);
  const days = borrower && borrower.type === 'park' ? 30 : 1;
  return addDays(loan.returnedOn || loan.end, days);
}

function earliestStart(loans, workId, today) {
  return loansOfWork(loans, workId)
    .map(freeFrom)
    .reduce((latest, day) => (day > latest ? day : latest), today);
}

module.exports = { validateLoan, loansOfWork, isAvailable, earliestStart };
