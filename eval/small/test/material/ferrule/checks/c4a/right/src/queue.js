'use strict';

const BENCH_HOURS_PER_DAY = 5;
const GLUE_CURE_DAYS = 2;
const CLOSED = [0, 1];

function addDays(date, days) {
  const moved = new Date(`${date}T00:00:00Z`);
  moved.setUTCDate(moved.getUTCDate() + days);
  return moved.toISOString().slice(0, 10);
}

function hoursOf(job, table) {
  return job.repairs.reduce(
    (sum, { code, qty = 1 }) => sum + table.repairs[code].hours * qty,
    0,
  );
}

// The date to tell the customer. queuedHours is the work already waiting.
function promiseDate(job, queuedHours, today, table) {
  const hours = queuedHours + hoursOf(job, table);
  let days = Math.max(1, Math.ceil(hours / BENCH_HOURS_PER_DAY));
  // a glued shaft stays in the clamps before anyone may lean on it
  if (job.repairs.some((r) => r.code === 'shaft')) days += GLUE_CURE_DAYS;
  const month = Number(today.slice(5, 7));
  if (month >= 10) days += 6;
  let date = today;
  while (days > 0) {
    date = addDays(date, 1);
    if (!CLOSED.includes(new Date(date).getUTCDay())) days -= 1;
  }
  while (new Date(date).getUTCDay() === 6 || CLOSED.includes(new Date(date).getUTCDay())) date = addDays(date, 1);
  return date;
}

module.exports = { addDays, hoursOf, promiseDate };
