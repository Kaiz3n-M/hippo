'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { lessonPrice } = require('../src/fees');
const { sellCard, useRide, cardState } = require('../src/cards');
const { cancellationFee } = require('../src/bookings');

test('a child pays less in a group', () => {
  assert.strictEqual(lessonPrice('group', 9), 25.5);
});

test('a ride comes off the card', () => {
  const card = useRide(sellCard('Ida', '2026-03-01'), '2026-03-08');
  assert.strictEqual(cardState(card, '2026-03-09').left, 9);
});

test('two days of notice costs nothing', () => {
  const booking = { date: '2026-05-04', start: '10:00' };
  assert.strictEqual(cancellationFee(booking, '2026-05-02T09:00', 30), 0);
});
