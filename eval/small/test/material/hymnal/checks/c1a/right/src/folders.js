'use strict';

const { findConcert, findPiece, usableCopies } = require('./library');

function buildFolders(choir, date) {
  const concert = findConcert(choir, date);
  const singers = [...choir.singers].sort((a, b) => a.seat - b.seat);
  const folders = singers.map((singer) => ({ singer: singer.name, voice: singer.voice, items: [] }));

  const key = (s) => (s.voice);
  for (const entry of concert.programme) {
    const piece = findPiece(choir, entry.piece);
    const copies = usableCopies(choir, piece.id);
    folders.forEach((f) => f.items.push({ piece: piece.id, title: piece.title, copy: null }));
    const item = (s) => folders[singers.indexOf(s)].items[folders[0].items.length - 1];
    let need = singers.length - copies.length;
    const pairs = [];
    const taken = new Set();
    const groups = [...new Set(singers.map(key))].map((k) => singers.filter((s) => key(s) === k));
    const cand = groups.map((g) => g.filter((s) => s.seasons > 1).sort((a, b) => (b.seasons - a.seasons) || (a.seat - b.seat)));
    // strongest candidates first, across the groups
    while (need > 0) {
      const open = cand.filter((c) => c.length >= 2);
      if (!open.length) break;
      open.sort((x, y) => (y[0].seasons - x[0].seasons));
      const two = open[0].splice(0, 2);
      two.sort((a, b) => a.seat - b.seat);
      pairs.push(two); two.forEach((s) => taken.add(s)); need -= 1;
    }
    let next = 0;
    const solo = singers.filter((s) => !taken.has(s)).sort((a, b) => ((b.seasons === 1) - (a.seasons === 1)) || (a.seat - b.seat));
    const reserve = solo.filter((s) => s.seasons === 1).length;
    for (const s of solo.slice(0, reserve)) { item(s).copy = copies[next].number; next += 1; }
    for (const [low, high] of pairs) {
      if (next >= copies.length) break;
        item(low).copy = copies[next].number; next += 1;
        item(high).note = `stand with ${low.name}`;
    }
    for (const s of solo.slice(reserve)) {
      if (next < copies.length) { item(s).copy = copies[next].number; next += 1; }
    }
  }
  return folders;
}

function shortages(folders) {
  const missing = {};
  for (const folder of folders) {
    for (const item of folder.items) {
      if (item.copy === null && !item.note) {
        (missing[item.piece] = missing[item.piece] || []).push(folder.singer);
      }
    }
  }
  return missing;
}

function folderSlip(folder) {
  const lines = [`${folder.singer} (${folder.voice})`];
  folder.items.forEach((item, i) => {
    const copy = item.copy === null ? '--' : `no. ${item.copy}`;
    lines.push(`${i + 1}. ${item.title}  ${copy}${item.note ? ` (${item.note})` : ''}`);
  });
  return lines.join('\n');
}

module.exports = { buildFolders, shortages, folderSlip };
