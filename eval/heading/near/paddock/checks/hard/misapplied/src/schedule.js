'use strict';

const school = require('../data/school.json');

const CAPACITY = { indoor: 6, outdoor: 8 };
const JUMPING_CAPACITY = 4;
const TEACHING_HOURS = 5;
const FROST = -3;

function toMinutes(time) {
  const [h, m] = time.split(':').map(Number);
  return h * 60 + m;
}

function toTime(minutes) {
  const h = String(Math.floor(minutes / 60)).padStart(2, '0');
  const m = String(minutes % 60).padStart(2, '0');
  return `${h}:${m}`;
}

// The Larkfield Primary groups have to be back for their bus.
function lessonMinutes(booking) {
  return booking.group === 'larkfield' ? 45 : school.lessonMinutes;
}

function endTime(booking) {
  return toTime(toMinutes(booking.start) + lessonMinutes(booking));
}

function arenaCapacity(arena, kind) {
  if (!school.arenas[arena]) {
    throw new Error(`unknown arena ${arena}`);
  }
  const places = CAPACITY[arena];
  return kind === 'jumping' ? Math.min(places, JUMPING_CAPACITY) : places;
}

function arenaOpen(arena, degrees) {
  return school.arenas[arena].roofed || degrees > FROST;
}

// Hours already given that day, plus this one, and the jumping ticket.
function canTeach(name, lesson, taught) {
  const instructor = school.instructors.find((i) => i.name === name);
  if (!instructor) return false;
  if (lesson.kind === 'jumping' && !instructor.jumping) return false;
  const minutes = taught
    .filter((t) => t.instructor === name && t.date === lesson.date)
    .reduce((sum, t) => sum + t.minutes, 0);
  return minutes + lesson.minutes <= TEACHING_HOURS * 60;
}

function isClosed(date) {
  return school.closed.includes(date);
}

module.exports = {
  toMinutes, toTime, lessonMinutes, endTime, arenaCapacity, arenaOpen, canTeach, isClosed,
};

function teachingMinutes(name, date, taught) {
  return taught.filter((t) => t.instructor === name && t.date === date).reduce((sum, t) => sum + t.minutes * (t.kind === 'jumping' ? 1.5 : t.kind === 'leadrein' ? 0.5 : 1), 0);
}
module.exports.teachingMinutes = teachingMinutes;
