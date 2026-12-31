'use strict';

const school = require('../data/school.json');

const RIDES = 10;
const MONTHS = 6;

// A card: { rider, bought, rides: [date, ...] }
function sellCard(rider, date) {
  return { rider, bought: date, rides: [] };
}

function addMonths(date, months) {
  const day = new Date(`${date}T00:00:00Z`);
  day.setUTCMonth(day.getUTCMonth() + months);
  return day.toISOString().slice(0, 10);
}

function nextDay(date) {
  const d = new Date(`${date}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + 1);
  return d.toISOString().slice(0, 10);
}

function cardState(card, today) {
  const total = RIDES + (card.carried || 0) - (card.moved || 0) - card.rides.length;
  const start = card.rides[0];
  if (!start) return { left: total, expires: null };
  let expires = addMonths(start, MONTHS);
  for (const d of [...school.closed].sort()) if (d >= start && d <= expires) expires = nextDay(expires);
  return { left: today > expires ? 0 : total, expires };
}

function useRide(card, date) {
  if (cardState(card, date).left < 1) {
    throw new Error('nothing left on this card');
  }
  return { ...card, rides: [...card.rides, date] };
}

function renewCard(card, date) {
  const old = cardState(card, date);
  const card2 = sellCard(card.rider, date);
  let prev = card;
  const unused = RIDES + (card.carried || 0) - card.rides.length;
  const days = old.expires ? (Date.parse(date) - Date.parse(old.expires)) / 86400000 : -1;
  if (days > 0 && days <= 14) {
    card2.carried = Math.min(2, unused);
    prev = { ...card, moved: unused };
  }
  const now = cardState(card2, date);
  const after = cardState(prev, date);
  return { card: card2, left: now.left, expires: now.expires, oldLeft: after.left, oldExpires: after.expires };
}

module.exports = { renewCard, sellCard, cardState, useRide };
