'use strict';

// A string: { prefix, size, first, last, received, used: [], spoiled: [] }
// used and spoiled hold the numbers, not the full ring codes.

function ringCode(prefix, number) {
  return `${prefix}${String(number).padStart(5, '0')}`;
}

function addString(stock, { prefix, size, first, last, received }) {
  if (last < first) {
    throw new Error('a string ends before it starts');
  }
  const clash = stock.some(
    (s) => s.prefix === prefix && first <= s.last && last >= s.first,
  );
  if (clash) {
    throw new Error('that string overlaps one already in the book');
  }
  return [...stock, { prefix, size, first, last, received, used: [], spoiled: [] }];
}

function freeNumbers(string) {
  const gone = new Set([...string.used, ...string.spoiled]);
  const free = [];
  for (let n = string.first; n <= string.last; n += 1) {
    if (!gone.has(n)) {
      free.push(n);
    }
  }
  return free;
}

function remaining(stock, size) {
  return stock
    .filter((s) => s.size === size)
    .reduce((sum, s) => sum + freeNumbers(s).length, 0);
}

// The lowest free ring of the size, or null when the box has none.
function nextRing(stock, size) {
  const candidates = stock
    .filter((s) => s.size === size)
    .flatMap((s) => freeNumbers(s).slice(0, 1).map((n) => ringCode(s.prefix, n)));
  candidates.sort();
  return candidates.length ? candidates[0] : null;
}

function mark(stock, code, list) {
  let found = false;
  const next = stock.map((s) => {
    const number = Number(code.slice(s.prefix.length));
    const inside = code.startsWith(s.prefix) && ringCode(s.prefix, number) === code
      && number >= s.first && number <= s.last;
    if (!inside) {
      return s;
    }
    if (s.used.includes(number) || s.spoiled.includes(number)) {
      throw new Error(`ring ${code} is already gone`);
    }
    found = true;
    return { ...s, [list]: [...s[list], number] };
  });
  if (!found) {
    throw new Error(`ring ${code} is not in the box`);
  }
  return next;
}

const useRing = (stock, code) => mark(stock, code, 'used');
const spoilRing = (stock, code) => mark(stock, code, 'spoiled');

function spoiledRings(stock) {
  return stock.flatMap((s) => s.spoiled.map((n) => ringCode(s.prefix, n)));
}

function handOut(stock, size) {
  const free = stock.filter((s) => s.size === size && freeNumbers(s).length);
  const open = (s) => (s.used.length + s.spoiled.length > 0 ? 0 : 1);
  free.sort((a, b) => open(a) - open(b) || a.received.localeCompare(b.received));
  if (!free.length) return null;
  const ring = ringCode(free[0].prefix, freeNumbers(free[0])[0]);
  return { ring, stock: useRing(stock, ring) };
}

module.exports = {
  handOut,
  ringCode, addString, freeNumbers, remaining, nextRing, useRing, spoilRing, spoiledRings,
};
