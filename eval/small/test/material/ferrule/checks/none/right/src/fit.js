'use strict';

const FERRULE_ALLOWANCE_CM = 1.5;
const FERRULE_SIZES_MM = [16, 19, 22, 25];

// wristCm: floor to wrist crease, measured with the shoes on.
function stickCutLength(wristCm) {
  const length = Math.round(wristCm * 2) / 2;
  return length - FERRULE_ALLOWANCE_CM;
}

// The shaft is never sanded down: take the next size up and wind thread
// into the gap.
function ferruleFor(shaftMm) {
  const size = FERRULE_SIZES_MM.find((s) => s >= shaftMm);
  if (size === undefined) return null;
  return { size, shimMm: Math.round((size - shaftMm) * 10) / 10 };
}

function fitStick(wristCm, shaftMm) {
  return { cutCm: stickCutLength(wristCm), ferrule: ferruleFor(shaftMm) };
}

module.exports = { stickCutLength, ferruleFor, fitStick };
