'use strict';
// No network: release files are made here, or read from HIPPO_RELEASE_DIR.
const { test } = require('node:test');
const assert = require('node:assert');
const { spawn, spawnSync } = require('node:child_process');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const zlib = require('node:zlib');

const { fromTarGz, fromZip } = require('../lib/archive');
const { binary } = require('../lib/install');
const { command } = require('../lib/main');
const { TARGETS, target } = require('../lib/platform');
const { run } = require('../lib/run');
const pkg = require('../package.json');
const shipped = require('../checksums.json');

const ROOT = path.join(__dirname, '..');
const unix = { skip: process.platform === 'win32' };
const sha = (data) => crypto.createHash('sha256').update(data).digest('hex');
const scratch = () => fs.mkdtempSync(path.join(os.tmpdir(), 'hippo-npm-'));

function tarGz(entries) {
  const blocks = [];
  for (const [name, data] of Object.entries(entries)) {
    const header = Buffer.alloc(512);
    header.write(name, 0);
    header.write(data.length.toString(8).padStart(11, '0'), 124);
    header.write('0', 156);
    blocks.push(header, data, Buffer.alloc((512 - (data.length % 512)) % 512));
  }
  return zlib.gzipSync(Buffer.concat([...blocks, Buffer.alloc(1024)]));
}

function zip(name, data, method) {
  const packed = method === 8 ? zlib.deflateRawSync(data) : data;
  const local = Buffer.alloc(30);
  local.writeUInt32LE(0x04034b50, 0);
  local.writeUInt16LE(method, 8);
  local.writeUInt32LE(packed.length, 18);
  local.writeUInt16LE(name.length, 26);
  const central = Buffer.alloc(46);
  central.writeUInt32LE(0x02014b50, 0);
  central.writeUInt16LE(method, 10);
  central.writeUInt32LE(packed.length, 20);
  central.writeUInt16LE(name.length, 28);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(1, 10);
  end.writeUInt32LE(30 + name.length + packed.length, 16);
  return Buffer.concat([local, Buffer.from(name), packed, central, Buffer.from(name), end]);
}

test('the package fixes a checksum for every platform of its version', () => {
  assert.strictEqual(shipped.version, pkg.version);
  assert.deepStrictEqual(Object.keys(shipped.files).sort(), Object.values(TARGETS).sort());
  for (const value of Object.values(shipped.files)) assert.match(value, /^[0-9a-f]{64}$/);
  assert.strictEqual(pkg.dependencies, undefined);
  // Never to whatever mirror the machine that publishes is set to.
  assert.strictEqual(pkg.publishConfig.registry, 'https://registry.npmjs.org/');
  for (const hook of ['preinstall', 'install', 'postinstall']) assert.strictEqual(pkg.scripts[hook], undefined);
});

test('the release workflow builds what the package asks for', () => {
  const file = path.join(ROOT, '..', '.github', 'workflows', 'release.yml');
  const built = [...fs.readFileSync(file, 'utf8').matchAll(/target: ([a-z0-9_-]+) \}/g)].map((m) => m[1]);
  assert.deepStrictEqual(built.sort(), Object.values(TARGETS).sort());
});

test('platforms', () => {
  const release = { version: '1.0.0', files: shipped.files, glibc: { 'x86_64-unknown-linux-gnu': '2.43' } };
  assert.strictEqual(target(release, 'darwin', 'arm64', null), 'aarch64-apple-darwin');
  assert.strictEqual(target(release, 'win32', 'x64', null), 'x86_64-pc-windows-msvc');
  assert.strictEqual(target(release, 'linux', 'x64', '2.43'), 'x86_64-unknown-linux-gnu');
  assert.throws(() => target(release, 'linux', 'x64', '2.39'), /needs glibc 2\.43 or newer, this system has 2\.39.*cargo install/);
  assert.throws(() => target(release, 'linux', 'x64', null), /needs glibc.*cargo install/);
  assert.throws(() => target(release, 'win32', 'arm64', null), /no released binary for win32 arm64.*cargo install/);
  assert.throws(() => target(release, 'freebsd', 'x64', null), /no released binary for freebsd x64/);
});

test('archives', () => {
  const data = crypto.randomBytes(1500);
  const tar = tarGz({ 'n/README.md': Buffer.from('x'), 'n/hippo-mem': data });
  assert.deepStrictEqual(fromTarGz(tar, 'n/hippo-mem'), data);
  assert.throws(() => fromTarGz(tar, 'n/other'), /holds no/);
  for (const method of [0, 8]) {
    assert.deepStrictEqual(fromZip(zip('n/hippo-mem.exe', data, method), 'n/hippo-mem.exe'), data);
    assert.deepStrictEqual(fromZip(zip('n\\hippo-mem.exe', data, method), 'n/hippo-mem.exe'), data);
  }
  assert.throws(() => fromZip(Buffer.from('not a zip at all, but long enough'), 'x'), /not a zip/);
});

function fake(version, triple = 'x86_64-unknown-linux-gnu') {
  const data = Buffer.from(`program ${version}`);
  const name = `hippo-mem-v${version}-${triple}`;
  const archive = triple.includes('windows')
    ? zip(`${name}/hippo-mem.exe`, data, 8)
    : tarGz({ [`${name}/hippo-mem`]: data });
  return { data, archive, release: { version, files: { [triple]: sha(archive) } }, target: triple };
}

test('a download is checked, kept, and not made twice', async () => {
  const env = { HIPPO_NPM_DIR: scratch() };
  const one = fake('1.0.0');
  const asked = [];
  const get = async (url) => (asked.push(url), one.archive);
  const options = { release: one.release, target: one.target, env, get, log: () => {} };
  const file = await binary(options);
  assert.strictEqual(await binary(options), file);
  assert.deepStrictEqual(asked, [
    'https://github.com/Kaiz3n-M/hippo-mem/releases/download/v1.0.0/hippo-mem-v1.0.0-x86_64-unknown-linux-gnu.tar.gz',
  ]);
  assert.deepStrictEqual(fs.readFileSync(file), one.data);
  if (process.platform !== 'win32') assert.strictEqual(fs.statSync(file).mode & 0o111, 0o111);
});

test('a wrong checksum leaves nothing behind', async () => {
  const env = { HIPPO_NPM_DIR: scratch() };
  const one = fake('1.0.0', 'x86_64-pc-windows-msvc');
  const get = async () => Buffer.concat([one.archive, Buffer.from('!')]);
  await assert.rejects(binary({ release: one.release, target: one.target, env, get, log: () => {} }), /checksum mismatch/);
  assert.deepStrictEqual(fs.readdirSync(env.HIPPO_NPM_DIR), []);
});

test('setup runs from a path that stays across versions', async () => {
  const env = { HIPPO_NPM_DIR: scratch() };
  const get = (one) => async () => one.archive;
  const call = (one, setup) =>
    binary({ release: one.release, target: one.target, setup, env, get: get(one), log: () => {} });
  const [old, young] = [fake('1.0.0'), fake('1.1.0')];
  const stable = path.join(env.HIPPO_NPM_DIR, 'bin', 'hippo-mem');
  assert.strictEqual(await call(old, true), stable);
  assert.strictEqual(await call(old, false), stable);
  // Another version runs from its own folder and leaves the agents' one alone.
  assert.notStrictEqual(await call(young, false), stable);
  assert.deepStrictEqual(fs.readFileSync(stable), old.data);
  assert.strictEqual(await call(young, true), stable);
  assert.deepStrictEqual(fs.readFileSync(stable), young.data);
});

test('a damaged program is fetched again, the one for the agents too', async () => {
  const env = { HIPPO_NPM_DIR: scratch() };
  const one = fake('1.0.0');
  let asked = 0;
  const get = async () => ((asked += 1), one.archive);
  const call = (setup) => binary({ release: one.release, target: one.target, setup, env, get, log: () => {} });
  const own = await call(false);
  for (const left of ['', 'prog']) {
    fs.writeFileSync(own, left);
    assert.strictEqual(await call(false), own);
    assert.deepStrictEqual(fs.readFileSync(own), one.data);
  }
  assert.strictEqual(asked, 3);
  const stable = await call(true);
  fs.writeFileSync(stable, '');
  assert.strictEqual(await call(false), stable);
  assert.deepStrictEqual(fs.readFileSync(stable), one.data);
  assert.strictEqual(asked, 3);
});

test('a program that does not start says which folder to delete', unix, async () => {
  const file = path.join(scratch(), 'hippo-mem');
  fs.writeFileSync(file, 'no program', { mode: 0o644 });
  await assert.rejects(run(file, []), (error) => error.message.includes(`delete the folder ${path.dirname(file)}`));
});

// On macOS spawn throws for a file that is no program; elsewhere a shell may be tried.
test('so does one that is damaged at the right size', { skip: process.platform !== 'darwin' }, async () => {
  const file = path.join(scratch(), 'hippo-mem');
  fs.writeFileSync(file, Buffer.alloc(4096, 7), { mode: 0o755 });
  await assert.rejects(run(file, []), (error) => error.message.includes(`delete the folder ${path.dirname(file)}`));
});

test('the command is found behind global options', () => {
  assert.strictEqual(command(['setup', 'cursor']), 'setup');
  assert.strictEqual(command(['--db', 'serve', '--no-model', 'setup']), 'setup');
  assert.strictEqual(command(['remember', 'setup']), 'remember');
  assert.strictEqual(command(['--version']), undefined);
});

// The whole wrapper, with a shell script as the released program.
function installed(script) {
  const dir = scratch();
  const triple = target(shipped);
  const file = path.join(dir, `${shipped.version}-${triple}`, 'hippo-mem');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `#!/bin/sh\n${script}\n`, { mode: 0o755 });
  return { env: { ...process.env, HIPPO_NPM_DIR: dir }, bin: path.join(ROOT, 'bin', 'hippo-mem.js') };
}
// Skipped where the released binary would not run either.
const runs = (() => {
  try {
    return process.platform !== 'win32' && Boolean(target(shipped));
  } catch {
    return false;
  }
})();

test('stdin, stdout, arguments and the exit code pass through', { skip: !runs }, () => {
  const { env, bin } = installed('echo "args: $*" >&2; cat; exit 7');
  const input = Buffer.concat([Buffer.from('{"jsonrpc":"2.0"}\n\0'), crypto.randomBytes(300000)]);
  const out = spawnSync(process.execPath, [bin, 'serve', 'a b'], { env, input, maxBuffer: 1 << 22 });
  assert.strictEqual(out.status, 7);
  assert.deepStrictEqual(out.stdout, input);
  assert.strictEqual(out.stderr.toString(), 'args: serve a b\n');
});

for (const signal of ['SIGTERM', 'SIGINT', 'SIGHUP']) {
  test(`${signal} is sent on, and ends the wrapper the same way`, { skip: !runs, timeout: 20000 }, async () => {
    // `exec`: the program itself must get the signal.
    const { env, bin } = installed('echo $$; exec sleep 30');
    const child = spawn(process.execPath, [bin, 'serve'], { env, stdio: ['pipe', 'pipe', 'inherit'] });
    const pid = await new Promise((done) => child.stdout.once('data', (d) => done(Number(d))));
    child.kill(signal);
    const ended = await new Promise((done) => child.on('exit', (code, by) => done(by)));
    assert.strictEqual(ended, signal);
    assert.throws(() => process.kill(pid, 0), /ESRCH/);
  });
}

test('a failure is told on stderr only', unix, () => {
  const bin = path.join(ROOT, 'bin', 'hippo-mem.js');
  const env = { ...process.env, HIPPO_NPM_DIR: scratch(), HIPPO_NPM_BASE_URL: `file://${scratch()}` };
  const out = spawnSync(process.execPath, [bin, 'serve'], { env });
  assert.strictEqual(out.status, 1);
  assert.strictEqual(out.stdout.length, 0);
  assert.match(out.stderr.toString(), /^hippo-mem: /);
});

// With the files of the shipped version on disk (HIPPO_RELEASE_DIR): they are
// what checksums.json says, and each one unpacks.
const dir = process.env.HIPPO_RELEASE_DIR;
test('the released files', { skip: !dir }, async () => {
  const { release } = require('../scripts/release');
  assert.deepStrictEqual(release(shipped.version, dir), shipped);
  for (const triple of Object.values(TARGETS)) {
    const env = { HIPPO_NPM_DIR: scratch() };
    const get = async (url) => fs.readFileSync(path.join(dir, url.split('/').pop()));
    const file = await binary({ release: shipped, target: triple, env, get, log: () => {} });
    assert.ok(fs.statSync(file).size > 1e7, triple);
    fs.rmSync(env.HIPPO_NPM_DIR, { recursive: true, force: true });
  }
});
