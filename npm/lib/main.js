'use strict';
const release = require('../checksums.json');
const { binary } = require('./install');
const { target } = require('./platform');
const { run } = require('./run');

// Options of hippo-mem that may stand before the command and take a value.
const VALUED = ['--db', '--model', '--reranker', '--encoder'];

function command(args) {
  return args.find((arg, i) => !arg.startsWith('-') && !VALUED.includes(args[i - 1]));
}

async function main(args) {
  const file = await binary({
    release,
    target: target(release),
    setup: command(args) === 'setup',
    log: (line) => process.stderr.write(`hippo-mem: ${line}\n`),
  });
  await run(file, args);
}

module.exports = { command, main };
