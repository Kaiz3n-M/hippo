'use strict';

const { daysBetween } = require('./dates');

const SEVERITIES = ['advisory', 'at-risk', 'dangerous'];
const AT_RISK_GRACE_DAYS = 90;

function addDefect(register, finding) {
  if (!SEVERITIES.includes(finding.severity)) {
    throw new Error(`unknown severity: ${finding.severity}`);
  }
  const entry = {
    id: register.length + 1,
    applianceId: finding.applianceId,
    code: finding.code,
    severity: finding.severity,
    found: finding.date,
    closed: null,
  };
  return [...register, entry];
}

// Only somebody who has been up the ladder can say a fault is gone.
function closeDefect(register, id, date, by) {
  if (!by || by.role !== 'sweep') {
    throw new Error('a defect is closed by a sweep after looking at it');
  }
  return register.map((d) => (d.id === id ? { ...d, closed: date } : d));
}

function openDefects(register, applianceId) {
  return register.filter((d) => d.applianceId === applianceId && !d.closed);
}

function applianceStatus(register, applianceId, today) {
  const open = openDefects(register, applianceId);
  const stale = (d) => daysBetween(d.found, today) > AT_RISK_GRACE_DAYS;
  if (open.some((d) => d.severity === 'dangerous')) {
    return 'do-not-use';
  }
  if (open.some((d) => d.severity === 'at-risk' && stale(d))) {
    return 'do-not-use';
  }
  if (open.some((d) => d.severity === 'at-risk')) {
    return 'use-with-care';
  }
  return 'ok';
}

module.exports = { SEVERITIES, addDefect, closeDefect, openDefects, applianceStatus };
