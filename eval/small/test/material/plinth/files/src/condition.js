'use strict';

const OFFICE_SCRATCH_CHARGE = 60;

/*
 * What a return means. `level` is 0 (as lent), 1 (surface marks),
 * 2 (damage) or 3 (broken).
 */
function assessReturn(borrower, level) {
  if (![0, 1, 2, 3].includes(level)) {
    throw new RangeError(`unknown damage level ${level}`);
  }
  if (level >= 2) {
    return { status: 'repair', charge: 0, needsReport: true };
  }
  const charged = level === 1 && borrower.type === 'office';
  return {
    status: 'available',
    charge: charged ? OFFICE_SCRATCH_CHARGE : 0,
    needsReport: false,
  };
}

module.exports = { assessReturn };
