'use strict';

function daysBetween(from, to) {
  return Math.round((Date.parse(to) - Date.parse(from)) / 86400000);
}

// Everything that is finished and still on the shelf, longest first.
function waiting(tickets, today) {
  return tickets
    .filter((t) => t.state === 'ready')
    .map((t) => ({ id: t.id, name: t.customer.name, days: daysBetween(t.readyOn, today) }))
    .sort((a, b) => b.days - a.days);
}

function readyText(ticket) {
  return `Hello ${ticket.customer.name}, your ${ticket.item} (${ticket.id}) is ready to collect.`;
}

module.exports = { daysBetween, waiting, readyText };
