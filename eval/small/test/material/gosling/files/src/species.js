'use strict';

const table = require('../data/species.json');

function species(code) {
  const found = table[code];
  if (!found) {
    throw new Error(`unknown species ${code}`);
  }
  return found;
}

function ringSize(code) {
  return species(code).ring;
}

module.exports = { species, ringSize };
