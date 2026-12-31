'use strict';

const STATES = ['taken-in', 'on-bench', 'ready', 'collected', 'cancelled'];

// Numbers look like F-26-014 and start again every January. A cancelled
// ticket keeps its number.
function nextNumber(tickets, date) {
  const prefix = `F-${date.slice(2, 4)}-`;
  const used = tickets
    .filter((t) => t.id.startsWith(prefix))
    .map((t) => Number(t.id.slice(prefix.length)));
  const next = used.length ? Math.max(...used) + 1 : 1;
  return prefix + String(next).padStart(3, '0');
}

// date is 'YYYY-MM-DD'; customer is { name, mobile, address, account }
function openTicket(tickets, item, customer, date) {
  return {
    id: nextNumber(tickets, date),
    item,
    customer,
    takenIn: date,
    state: 'taken-in',
    readyOn: null,
    reminders: [],
  };
}

function moveTo(ticket, state, date) {
  if (!STATES.includes(state)) throw new Error(`unknown state: ${state}`);
  const moved = { ...ticket, state };
  if (state === 'ready') moved.readyOn = date;
  return moved;
}

module.exports = { STATES, nextNumber, openTicket, moveTo };
