'use strict';

const NUMBER = /^PL-(\d{4})-(\d{3})$/;

function isInventoryNumber(text) {
  return NUMBER.test(text);
}

/* Withdrawn works stay in the list, so their numbers are never given again. */
function nextNumber(works, year) {
  let highest = 0;
  for (const work of works) {
    const match = NUMBER.exec(work.id);
    if (match && Number(match[1]) === year) {
      highest = Math.max(highest, Number(match[2]));
    }
  }
  return `PL-${year}-${String(highest + 1).padStart(3, '0')}`;
}

function findWork(works, id) {
  const work = works.find((candidate) => candidate.id === id);
  if (!work) throw new Error(`unknown work ${id}`);
  return work;
}

function lendable(works) {
  return works.filter((work) => !work.withdrawn && work.status !== 'repair');
}

function addWork(works, details, year) {
  return [...works, { id: nextNumber(works, year), ...details }];
}

module.exports = { isInventoryNumber, nextNumber, findWork, lendable, addWork };
