'use strict';

const { daysBetween } = require('./dates');

const LEAD_DAYS = 28;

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

module.exports = { LEAD_DAYS, earliestDue, channelFor, wording, firstReminders };
