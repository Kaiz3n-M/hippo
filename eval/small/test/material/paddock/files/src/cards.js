'use strict';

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

function cardState(card, today) {
  const expires = addMonths(card.bought, MONTHS);
  const left = today > expires ? 0 : RIDES - card.rides.length;
  return { left, expires };
}

function useRide(card, date) {
  if (cardState(card, date).left < 1) {
    throw new Error('nothing left on this card');
  }
  return { ...card, rides: [...card.rides, date] };
}

module.exports = { sellCard, cardState, useRide };
