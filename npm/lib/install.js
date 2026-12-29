'use strict';
// Gets the release file once, checks it against the SHA-256 that came with
// this package, and keeps the binary in ~/.hippo/npm.
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { fromTarGz, fromZip } = require('./archive');

const RELEASES = 'https://github.com/Kaiz3n-M/hippo-mem/releases/download';

function folder(env = process.env) {
  return env.HIPPO_NPM_DIR || path.join(os.homedir(), '.hippo', 'npm');
}

// HIPPO_NPM_BASE_URL names a mirror of the release downloads (https: or
// file:). What it gives is checked like the original.
async function download(url) {
  if (url.startsWith('file:')) return fs.promises.readFile(new URL(url));
  // GitHub's download server fails now and then for a few seconds (503).
  let last;
  for (const wait of [1, 2, 4, 8, 0]) {
    try {
      const reply = await fetch(url, { signal: AbortSignal.timeout(180000) });
      if (reply.ok) return Buffer.from(await reply.arrayBuffer());
      last = new Error(`${url} answered ${reply.status}`);
      if (reply.status === 404) break;
    } catch (error) {
      last = new Error(`${url}: ${(error.cause && error.cause.message) || error.message}`);
    }
    if (wait) await new Promise((done) => setTimeout(done, wait * 1000));
  }
  throw new Error(`the download failed (${last.message})`);
}

// Puts `data` at `file` in one step, so that no half file is ever run. Windows
// does not replace a running program, but lets it be renamed.
function place(file, data) {
  fs.mkdirSync(path.dirname(file), { recursive: true, mode: 0o700 });
  const next = `${file}.new-${process.pid}`;
  fs.writeFileSync(next, data, { mode: 0o755 });
  try {
    fs.renameSync(next, file);
  } catch (error) {
    try {
      fs.renameSync(file, `${file}.old-${process.pid}`);
      fs.renameSync(next, file);
    } catch {
      fs.rmSync(next, { force: true });
      // Another process put it there first.
      if (!fs.existsSync(file)) throw error;
    }
  }
}

function read(file) {
  try {
    return fs.readFileSync(file, 'utf8');
  } catch {
    return '';
  }
}

// The path of the binary to run. Every version has a folder of its own.
// `setup` writes the path it runs from into the agents' settings, so it runs
// from bin/, which stays the same from version to version.
async function binary({ release, target, setup, env = process.env, get = download, log }) {
  const windows = target.includes('windows');
  const exe = windows ? 'hippo-mem.exe' : 'hippo-mem';
  const root = folder(env);
  const own = path.join(root, `${release.version}-${target}`, exe);
  const stable = path.join(root, 'bin', exe);
  const mark = path.join(root, 'bin', 'version');
  const current = read(mark) === release.version && fs.existsSync(stable);
  if (current) return stable;

  if (!fs.existsSync(own)) {
    const name = `hippo-mem-v${release.version}-${target}`;
    const file = `${name}.${windows ? 'zip' : 'tar.gz'}`;
    const base = env.HIPPO_NPM_BASE_URL || RELEASES;
    log(`downloading ${file} (once)`);
    const archive = await get(`${base}/v${release.version}/${file}`);
    const sha = crypto.createHash('sha256').update(archive).digest('hex');
    if (sha !== release.files[target]) {
      throw new Error(`checksum mismatch for ${file}, not running it`);
    }
    place(own, (windows ? fromZip : fromTarGz)(archive, `${name}/${exe}`));
    log(`checksum verified, kept in ${path.dirname(own)}`);
  }
  if (!setup) return own;
  place(stable, fs.readFileSync(own));
  place(mark, release.version);
  return stable;
}

module.exports = { RELEASES, binary, download, folder };
