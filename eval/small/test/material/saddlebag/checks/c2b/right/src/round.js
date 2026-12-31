'use strict';

const { distance, DEPOT } = require('./zones');

function stopsOf(job) {
  return [
    { job: job.id, type: 'pickup', at: job.pickup },
    { job: job.id, type: 'drop', at: job.drop },
  ];
}

function planRound(jobs, start = DEPOT, now = 0) {
  const open = jobs.flatMap(stopsOf);
  const byId = new Map(jobs.map((j) => [j.id, j]));
  const loaded = new Map(); // job id -> stops made since its pickup
  const round = [];
  let here = start;
  const take = (s) => {
    open.splice(open.indexOf(s), 1);
    for (const id of loaded.keys()) loaded.set(id, loaded.get(id) + 1);
    if (s.type === 'pickup') loaded.set(s.job, 0);
    else loaded.delete(s.job);
    round.push({ job: s.job, type: s.type });
    here = s.at;
  };
  jobs.filter((j) => j.dueBy !== null && j.dueBy - now < 25)
    .sort((x, y) => x.dueBy - y.dueBy)
    .forEach((j) => open.filter((s) => s.job === j.id).forEach(take));
  if (now < 600) {
    open.filter((s) => s.type === 'pickup' && byId.get(s.job).sender === 'Corn Hall').forEach(take);
  }
  while (open.length) {
    let able = open.filter((s) => s.type === 'pickup' || loaded.has(s.job));
    const hot = able.find((s) => s.type === 'drop' && byId.get(s.job).kind === 'food' && loaded.get(s.job) >= 1);
    if (hot) able = [hot];
    able.sort((x, y) => distance(here, x.at) - distance(here, y.at));
    take(able[0]);
  }
  return round;
}

module.exports = { planRound, stopsOf };
