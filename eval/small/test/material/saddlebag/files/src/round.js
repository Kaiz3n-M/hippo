'use strict';

const { distance, DEPOT } = require('./zones');

function stopsOf(job) {
  return [
    { job: job.id, type: 'pickup', at: job.pickup },
    { job: job.id, type: 'drop', at: job.drop },
  ];
}

// Nearest next stop, never dropping what has not been picked up.
function planRound(jobs, start = DEPOT) {
  const open = jobs.flatMap(stopsOf);
  const loaded = new Set();
  const round = [];
  let here = start;
  while (open.length) {
    let best = -1;
    for (let i = 0; i < open.length; i += 1) {
      const s = open[i];
      if (s.type === 'drop' && !loaded.has(s.job)) continue;
      if (best < 0 || distance(here, s.at) < distance(here, open[best].at)) best = i;
    }
    const [next] = open.splice(best, 1);
    if (next.type === 'pickup') loaded.add(next.job);
    round.push({ job: next.job, type: next.type });
    here = next.at;
  }
  return round;
}

module.exports = { planRound, stopsOf };
