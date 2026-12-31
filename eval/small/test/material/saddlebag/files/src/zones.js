'use strict';

// Points are kilometres east and north of the depot.
const DEPOT = { x: 0, y: 0 };

// Streets are not straight; this factor was measured on a few hundred runs.
const STREET_FACTOR = 1.3;

function distance(a, b) {
  const straight = Math.hypot(a.x - b.x, a.y - b.y);
  return Math.round(straight * STREET_FACTOR * 100) / 100;
}

function zoneOf(point) {
  const km = distance(DEPOT, point);
  if (km <= 2) return 1;
  if (km <= 4.5) return 2;
  return 3;
}

function jobZone(job) {
  return Math.max(zoneOf(job.pickup), zoneOf(job.drop));
}

module.exports = { DEPOT, distance, zoneOf, jobZone };
