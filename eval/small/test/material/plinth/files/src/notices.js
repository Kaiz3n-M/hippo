'use strict';

const { daysBetween } = require('./dates');

const NOTICE_DAYS = 45;

/* Loans that should get their ending letter today. */
function dueNotices(loans, today) {
  return loans.filter((loan) => {
    if (loan.returnedOn || loan.noticeSent) return false;
    const left = daysBetween(today, loan.end);
    return left >= 0 && left <= NOTICE_DAYS;
  });
}

function noticeText(loan, work, borrower) {
  return [
    `Dear ${borrower.contact},`,
    `the loan of "${work.title}" (${work.id}) ends on ${loan.end}.`,
    'Please tell us a date on which we can reach the work.',
  ].join('\n');
}

module.exports = { dueNotices, noticeText };
