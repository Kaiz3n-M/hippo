'use strict';

const { daysBetween } = require('./dates');

const LEAD_DAYS = 28;
const WAIT_DAYS = 14;

function earliestDue(customer) {
  const dates = customer.appliances.map((a) => a.due).filter(Boolean).sort();
  return dates[0] || null;
}

function channelFor(customer) {
  return customer.email ? 'email' : 'letter';
}

function wording(customer, due) {
  return `Dear ${customer.title} ${customer.name}, your chimney at ${customer.house} `
    + `${customer.street} is due for sweeping on ${due}. Please ring us to book a day.`;
}

// Households with a date within the lead time and nothing in the diary.
function firstReminders(customers, today) {
  const out = [];
  for (const customer of customers) {
    const due = earliestDue(customer);
    if (!due || customer.booked) {
      continue;
    }
    if (daysBetween(today, due) <= LEAD_DAYS) {
      out.push({
        customerId: customer.id,
        due,
        channel: channelFor(customer),
        text: wording(customer, due),
      });
    }
  }
  return out;
}

function secondReminders(customers, sent, today) {
  if (new Date(`${today}T00:00:00Z`).getUTCDay() === 1) {
    return [];
  }
  const home = new Map(customers.map((c) => [c.id, c]));
  const solid = (c) => (c.appliances.some((a) => ['wood', 'coal', 'smokeless'].includes(a.fuel)) ? 0 : 1);
  const due = sent.filter((s) => {
    const c = home.get(s.customerId);
    return c && !c.booked && daysBetween(s.sentOn, today) >= WAIT_DAYS;
  });
  due.sort((a, b) => solid(home.get(a.customerId)) - solid(home.get(b.customerId)) || a.due.localeCompare(b.due));
  return due.slice(0, 12).map((s) => {
    const c = home.get(s.customerId);
    return { customerId: c.id, due: s.due, channel: 'phone', text: `Ring ${c.name} on ${c.phone} about ${s.due}` };
  });
}

module.exports = { secondReminders, LEAD_DAYS, earliestDue, channelFor, wording, firstReminders };
