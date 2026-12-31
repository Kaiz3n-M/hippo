'use strict';

const { distance, DEPOT } = require('./zones');

function stopsOf(job) {
  return [
    { job: job.id, type: 'pickup', at: job.pickup },
    { job: job.id, type: 'drop', at: job.drop },
  ];
}

// Hot food and jobs due within the hour come first, the rest nearest first.
function planRound(jobs, start = DEPOT, now = 0) {
  const open = jobs.flatMap(stopsOf);
  const byId = new Map(jobs.map((j) => [j.id, j]));
  const loaded = new Set();
  const round = [];
  let here = start;
  const due = (s) => {
    const d = byId.get(s.job).dueBy;
    return d !== null && d - now <= 60 ? d : Infinity;
  };
  while (open.length) {
    const able = open.filter((s) => s.type === 'pickup' || loaded.has(s.job));
    able.sort((x, y) => due(x) - due(y) || distance(here, x.at) - distance(here, y.at));
    const hot = able.find((s) => s.type === 'drop' && byId.get(s.job).kind === 'food');
    const next = hot || able[0];
    open.splice(open.indexOf(next), 1);
    if (next.type === 'pickup') loaded.add(next.job);
    round.push({ job: next.job, type: next.type });
    here = next.at;
  }
  return round;
}

module.exports = { planRound, stopsOf };
