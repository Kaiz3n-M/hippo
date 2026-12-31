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
  const WEIGH = { jumping: 1.5, leadrein: 0.5 };
  const load = (l) => l.minutes * (WEIGH[l.kind] || 1);
  if (sameDay.reduce((s, b) => s + load(b), 0) + load(lesson) > 240) return false;
  const mins = (t) => Number(t.slice(0, 2)) * 60 + Number(t.slice(3));
  const all = [...sameDay, lesson].sort((a, b) => a.start.localeCompare(b.start));
  let run = 1;
  for (let i = 1; i < all.length; i += 1) {
    const off = mins(all[i].start) - mins(all[i - 1].start) - all[i - 1].minutes;
    if (run >= 2 && off < 30) return false;
    run = off <= 0 ? run + 1 : 1;
  }
  return true;
}

// The names of the horses that could be offered to the rider for a lesson.
function suggestHorses(rider, lesson, bookings, stable = horses) {
  return stable
    .filter((h) => canCarry(h, rider.weight))
    .filter((h) => rider.level !== 'beginner' || h.level === 'beginner')
    .filter((h) => canTake(h, lesson, bookings))
    .map((h) => h.name)
    .sort();
}

module.exports = {
  findHorse, canCarry, onLightWork, clearedByVet, canTake, suggestHorses,
};
