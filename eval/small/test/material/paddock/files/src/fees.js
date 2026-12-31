'use strict';

const school = require('../data/school.json');

function cents(amount) {
  return Math.round(amount * 100) / 100;
}

// Children under twelve pay less in a group, never on their own.
function lessonPrice(kind, age) {
  const base = school.prices[kind];
  if (base === undefined) {
    throw new Error(`unknown kind of lesson ${kind}`);
  }
  return kind === 'group' && age < 12 ? cents(base * 0.85) : base;
}

// riders: [{ name, age, lessons: [kind, ...] }] of one family.
// The third child and any after it, by age from the oldest, pays 20% less.
function monthlyBill(riders) {
  const children = riders.filter((r) => r.age < 18).sort((a, b) => b.age - a.age);
  const reduced = new Set(children.slice(2).map((r) => r.name));
  const lines = riders.map((r) => {
    const sum = r.lessons.reduce((s, kind) => s + lessonPrice(kind, r.age), 0);
    return { name: r.name, amount: cents(reduced.has(r.name) ? sum * 0.8 : sum) };
  });
  return { lines, total: cents(lines.reduce((s, l) => s + l.amount, 0)) };
}

module.exports = { lessonPrice, monthlyBill };
