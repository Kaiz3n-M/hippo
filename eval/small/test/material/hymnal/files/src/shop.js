'use strict';

const { findConcert, findPiece, usableCopies } = require('./library');

// How many new copies of one piece are wanted for the choir as it is now.
function copiesToBuy(choir, pieceId) {
  findPiece(choir, pieceId);
  const have = usableCopies(choir, pieceId).length;
  return Math.max(0, choir.singers.length - have);
}

// The shopping list for one concert. Borrowed music is not ours to buy.
function shoppingList(choir, date) {
  const concert = findConcert(choir, date);
  const list = [];
  const seen = new Set();
  for (const entry of concert.programme) {
    if (seen.has(entry.piece)) {
      continue;
    }
    seen.add(entry.piece);
    const piece = findPiece(choir, entry.piece);
    if (piece.lender) {
      continue;
    }
    const count = copiesToBuy(choir, piece.id);
    if (count > 0) {
      list.push({ piece: piece.id, title: piece.title, count });
    }
  }
  return list;
}

module.exports = { copiesToBuy, shoppingList };
