'use strict';
// The binary takes this process's place as far as a parent can tell: the same
// stdin, stdout and stderr (the file descriptors themselves, nothing is copied
// through Node), the signals sent on, and the same end.
const { spawn } = require('node:child_process');
const os = require('node:os');
const path = require('node:path');

const SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP', 'SIGQUIT'];

function run(file, args) {
  return new Promise((done, failed) => {
    const cannot = (error) => {
      const again = `If it is damaged, delete the folder ${path.dirname(file)} and run this again.`;
      failed(new Error(`could not start ${file}: ${error.message}. ${again}`));
    };
    let child;
    try {
      child = spawn(file, args, { stdio: 'inherit' });
    } catch (error) {
      // Some errors, ENOEXEC among them, are thrown here and not sent as an event.
      cannot(error);
      return;
    }
    const pass = SIGNALS.map((signal) => {
      const send = () => child.kill(signal);
      process.on(signal, send);
      return [signal, send];
    });
    const stop = () => pass.forEach(([signal, send]) => process.removeListener(signal, send));
    child.on('error', (error) => {
      stop();
      cannot(error);
    });
    child.on('exit', (code, signal) => {
      stop();
      if (signal) {
        // Die of the same signal; should that not end Node, the shell's number.
        process.exitCode = 128 + (os.constants.signals[signal] || 0);
        process.kill(process.pid, signal);
      } else {
        process.exitCode = code;
      }
      done();
    });
  });
}

module.exports = { run };
