'use strict';

const { findConcert, findPiece, usableCopies } = require('./library');

function buildFolders(choir, date) {
  const concert = findConcert(choir, date);
  const singers = [...choir.singers].sort((a, b) => a.seat - b.seat);
  const folders = singers.map((singer) => ({ singer: singer.name, voice: singer.voice, items: [] }));

  for (const entry of concert.programme) {
    const piece = findPiece(choir, entry.piece);
    const copies = usableCopies(choir, piece.id);
    folders.forEach((f) => f.items.push({ piece: piece.id, title: piece.title, copy: null }));
    const at = folders[0].items.length - 1;
    let need = Math.max(0, singers.length - copies.length);
    // share within a voice, starting from the back of the room
    const units = [];
    for (const v of ['S', 'A', 'T', 'B']) {
      const g = folders.filter((f) => f.voice === v);
      units.push(...g.map((f) => [f]));
    }
    for (let i = units.length - 1; i > 0 && need > 0; i -= 1) {
      if (units[i].length === 1 && units[i - 1].length === 1 && units[i][0].voice === units[i - 1][0].voice) {
        units.splice(i - 1, 2, [units[i - 1][0], units[i][0]]);
        need -= 1;
        i -= 1;
      }
    }
    units.forEach((unit, k) => {
      if (k >= copies.length) return;
      for (const f of unit) {
        f.items[at].copy = copies[k].number;
        const other = unit.find((o) => o !== f);
        if (other) f.items[at].note = `share with ${other.singer}`;
      }
    });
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
