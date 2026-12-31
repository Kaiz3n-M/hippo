'use strict';

const DAYS = 28;
const CATHEDRAL = 'St Aldhelm Cathedral';
const CATHEDRAL_DAYS = 14;

function addDays(isoDate, days) {
  const date = new Date(`${isoDate}T00:00:00Z`);
  if (Number.isNaN(date.getTime())) {
    throw new Error(`not a date: ${isoDate}`);
  }
  date.setUTCDate(date.getUTCDate() + days);
  return date.toISOString().slice(0, 10);
}

// The day a borrowed set has to be back with its owner.
function dueDate(loan) {
  const days = loan.lender === CATHEDRAL ? CATHEDRAL_DAYS : DAYS;
  return addDays(loan.arrived, days);
}

function overdue(loans, today) {
  return loans
    .filter((loan) => !loan.returned && dueDate(loan) < today)
    .map((loan) => ({ lender: loan.lender, piece: loan.piece, due: dueDate(loan) }));
}

function loanSlip(loan) {
  return `${loan.piece}: ${loan.copies} copies from ${loan.lender}, back by ${dueDate(loan)}`;
}

function bookIn(lender, piece, copies, arrived) {
  return { lender, piece, copies, arrived, due: addDays(arrived, CATHEDRAL_DAYS) };
}

module.exports = { addDays, dueDate, overdue, loanSlip, bookIn };
