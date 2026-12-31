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

function chase(tickets, today) {
  const list = [];
  for (const t of tickets) {
    if (t.state !== 'ready') continue;
    const days = daysBetween(t.readyOn, today);
    const sent = (t.reminders || []).length;
    if (sent >= 2 && days >= 180) {
      list.push({ id: t.id, name: t.customer.name, days, action: 'unclaimed', text: `${t.id}: no answer, move it off the shelf.` });
      continue;
    }
    const due = [21, 60][sent];
    if (due === undefined || days < due) continue;
    const action = t.customer.mobile ? 'text' : 'postcard';
    list.push({ id: t.id, name: t.customer.name, days, action, text: readyText(t) });
  }
  return list;
}

module.exports = { daysBetween, waiting, readyText, chase };
