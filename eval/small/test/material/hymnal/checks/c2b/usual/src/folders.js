'use strict';

const { findConcert, findPiece, usableCopies } = require('./library');

// One folder per singer, in seat order. Each entry is
// { piece, title, copy } where copy is the number written on the cover,
// or null when the shelf has run out.
function buildFolders(choir, date) {
  const concert = findConcert(choir, date);
  const singers = [...choir.singers].sort((a, b) => a.seat - b.seat);
  const folders = singers.map((singer) => ({
    singer: singer.name,
    voice: singer.voice,
    items: [],
  }));

  // in the order of the evening: by half, encores last
  const ordered = [...concert.programme].sort((a, b) => !!a.encore - !!b.encore || a.half - b.half);
  for (const entry of ordered) {
    const piece = findPiece(choir, entry.piece);
    const copies = usableCopies(choir, piece.id);
    folders.forEach((folder, index) => {
      folder.items.push({
        piece: piece.id,
        title: piece.title,
        copy: index < copies.length ? copies[index].number : null,
      });
    });
  }
  return folders;
}

// Which singers are left without a copy, per piece.
function shortages(folders) {
  const missing = {};
  for (const folder of folders) {
    for (const item of folder.items) {
      if (item.copy === null) {
        if (!missing[item.piece]) {
          missing[item.piece] = [];
        }
        missing[item.piece].push(folder.singer);
      }
    }
  }
  return missing;
}

function folderSlip(folder) {
  const lines = [`${folder.singer} (${folder.voice})`];
  folder.items.forEach((item, i) => {
    const copy = item.copy === null ? '--' : `no. ${item.copy}`;
    lines.push(`${i + 1}. ${item.title}  ${copy}`);
  });
  return lines.join('\n');
}

module.exports = { buildFolders, shortages, folderSlip };
