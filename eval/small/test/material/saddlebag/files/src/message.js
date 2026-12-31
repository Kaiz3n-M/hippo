'use strict';

const LIMIT = 160;

function join(parts) {
  return parts.filter(Boolean).join(' | ');
}

// One text message. The address is what the rider cannot do without.
function jobText(job) {
  const head = '#' + job.id;
  const full = join([head, job.address, job.sender, job.note]);
  if (full.length <= LIMIT) return full;

  const noSender = join([head, job.address, job.note]);
  if (noSender.length <= LIMIT) return noSender;

  const bare = join([head, job.address]);
  const room = LIMIT - bare.length - 3;
  if (room < 4) return bare;
  return join([bare, job.note.slice(0, room - 2) + '..']);
}

module.exports = { jobText, LIMIT };
