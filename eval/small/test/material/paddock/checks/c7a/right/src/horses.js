'use strict';

const horses = require('../data/horses.json');

const TACK_KG = 8;
const MAX_SHARE = 0.17;
const LESSONS_PER_DAY = 3;

function findHorse(name) {
  const horse = horses.find((h) => h.name === name);
  if (!horse) {
    throw new Error(`no horse called ${name}`);
  }
  return horse;
}

function canCarry(horse, riderKg) {
  return riderKg + TACK_KG <= horse.weight * MAX_SHARE;
}

// A horse back from lameness stays off jumping until lightUntil has passed.
function onLightWork(horse, date) {
  return Boolean(horse.lightUntil) && date <= horse.lightUntil;
}

// lightUntil: the day of the vet's all-clear plus seven days.
function clearedByVet(horse, date) {
  const until = new Date(`${date}T00:00:00Z`);
  until.setUTCDate(until.getUTCDate() + 7);
  return { ...horse, lightUntil: until.toISOString().slice(0, 10) };
}

// May the horse be put down for this lesson? bookings: all bookings so far.
function canTake(horse, lesson, bookings) {
  if (lesson.kind === 'jumping' && (!horse.jumps || onLightWork(horse, lesson.date))) {
    return false;
  }
  const sameDay = bookings.filter(
    (b) => b.horse === horse.name && b.date === lesson.date && !b.cancel,
  );
  if (sameDay.some((b) => b.start === lesson.start)) {
    return false;
  }
  return sameDay.length < LESSONS_PER_DAY;
}

function monday(date) {
  const d = new Date(`${date}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() - ((d.getUTCDay() + 6) % 7));
  return d.toISOString().slice(0, 10);
}

function suggestHorses(rider, lesson, bookings, stable = horses) {
  const week = bookings.filter((b) => !b.cancel && monday(b.date) === monday(lesson.date));
  const load = (h) => week.filter((b) => b.horse === h.name).length;
  const year = Number(lesson.date.slice(0, 4));
  return stable
    .filter((h) => canCarry(h, rider.weight))
    .filter((h) => rider.level !== 'beginner' || (h.level === 'beginner' && year - h.born >= 7))
    .filter((h) => canTake(h, lesson, bookings))
    .filter((h) => !week.some((b) => b.horse === h.name && b.rider === rider.name))
    .sort((a, b) => load(a) - load(b) || a.name.localeCompare(b.name))
    .map((h) => h.name).slice(0, 3);
}

module.exports = {
  findHorse, canCarry, onLightWork, clearedByVet, canTake, suggestHorses,
};
