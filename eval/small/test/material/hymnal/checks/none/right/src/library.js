'use strict';

const fs = require('node:fs');
const path = require('node:path');

const USABLE = new Set(['good', 'worn']);

function loadChoir(file) {
  const where = file || path.join(__dirname, '..', 'data', 'choir.json');
  return JSON.parse(fs.readFileSync(where, 'utf8'));
}

function findPiece(choir, pieceId) {
  const piece = choir.pieces.find((p) => p.id === pieceId);
  if (!piece) {
    throw new Error(`no piece ${pieceId}`);
  }
  return piece;
}

// Copies of one piece that can be handed out, lowest number first.
function usableCopies(choir, pieceId) {
  return choir.copies
    .filter((c) => c.piece === pieceId && USABLE.has(c.condition))
    .sort((a, b) => a.number - b.number);
}

function conditionCount(choir, pieceId) {
  const counts = { good: 0, worn: 0, torn: 0, lost: 0 };
  for (const copy of choir.copies) {
    if (copy.piece === pieceId) {
      counts[copy.condition] += 1;
    }
  }
  return counts;
}

function findConcert(choir, date) {
  const concert = choir.concerts.find((c) => c.date === date);
  if (!concert) {
    throw new Error(`no concert on ${date}`);
  }
  return concert;
}

function singersByVoice(singers) {
  const groups = { S: [], A: [], T: [], B: [] };
  for (const singer of singers) {
    groups[singer.voice].push(singer);
  }
  for (const voice of Object.keys(groups)) {
    groups[voice].sort((a, b) => a.seat - b.seat);
  }
  return groups;
}

function conditionReport(choir) {
  return choir.pieces.map((p) => ({ piece: p.id, title: p.title, ...conditionCount(choir, p.id) }));
}

module.exports = {
  conditionReport,
  loadChoir,
  findPiece,
  usableCopies,
  conditionCount,
  findConcert,
  singersByVoice,
};
