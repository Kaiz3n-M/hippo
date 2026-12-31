'use strict';

const KINDS = ['parcel', 'documents', 'food'];
const STATUSES = ['new', 'assigned', 'done', 'failed', 'cancelled'];
const FAIL_REASONS = ['nobody-home', 'refused', 'wrong-address', 'rider-problem'];

function createJob(input) {
  const job = {
    id: input.id,
    customer: input.customer || null,
    sender: input.sender || '',
    kind: input.kind || 'parcel',
    weightKg: input.weightKg || 1,
    pickup: input.pickup,
    drop: input.drop,
    address: input.address || '',
    note: input.note || '',
    dueBy: input.dueBy || null,
    date: input.date,
    status: input.status || 'new',
    rider: input.rider || null,
    failReason: input.failReason || null,
    waits: input.waits || null,
  };
  const problems = checkJob(job);
  if (problems.length) throw new Error(problems.join('; '));
  return job;
}

function checkJob(job) {
  const problems = [];
  if (!job.id) problems.push('no id');
  if (!KINDS.includes(job.kind)) problems.push('unknown kind ' + job.kind);
  if (!STATUSES.includes(job.status)) problems.push('unknown status ' + job.status);
  if (!job.pickup || !job.drop) problems.push('pickup and drop needed');
  if (job.weightKg <= 0) problems.push('weight must be above zero');
  if (job.failReason && !FAIL_REASONS.includes(job.failReason)) {
    problems.push('unknown fail reason ' + job.failReason);
  }
  return problems;
}

module.exports = { KINDS, STATUSES, FAIL_REASONS, createJob, checkJob };
