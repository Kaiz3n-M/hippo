'use strict';

const { canTake, findHorse } = require('./horses');
const { isClosed } = require('./schedule');

function book(bookings, request) {
  if (isClosed(request.date)) {
    throw new Error('the school is closed that day');
  }
  if (!canTake(findHorse(request.horse), request, bookings)) {
    throw new Error(`${request.horse} cannot take that lesson`);
  }
  const id = bookings.reduce((top, b) => Math.max(top, b.id), 0) + 1;
  return [...bookings, { paidBy: 'money', ...request, id }];
}

function hoursUntil(booking, at) {
  return (Date.parse(`${booking.date}T${booking.start}`) - Date.parse(at)) / 3600000;
}

// What is still to be paid when a lesson is called off at the time `at`
// (YYYY-MM-DDTHH:MM).
function cancellationFee(booking, at, price) {
  return hoursUntil(booking, at) >= 24 ? 0 : price;
}

function cancelBooking(bookings, id, at, reason) {
  return bookings.map((b) => (b.id === id ? { ...b, cancel: { at, reason } } : b));
}

// waiting: [{ rider, date, start, since }], the longest waiting first.
function nextInLine(waiting, date, start) {
  const queue = waiting
    .filter((w) => w.date === date && w.start === start)
    .sort((a, b) => a.since.localeCompare(b.since));
  return queue.length ? queue[0].rider : null;
}

function callOff(bookings, waiting, id, at, reason, price) {
  const b = bookings.find((x) => x.id === id);
  const late = hoursUntil(b, at) < 24;
  const excused = reason === 'ill' && at < `${b.date}T08:00`;
  return {
    bookings: cancelBooking(bookings, id, at, reason),
    money: late && !excused && b.paidBy !== 'card' ? price / 2 : 0,
    rides: late && !excused && b.paidBy === 'card' ? 1 : 0,
    offerTo: nextInLine(waiting, b.date, b.start),
  };
}

module.exports = { callOff, book, hoursUntil, cancellationFee, cancelBooking, nextInLine };
