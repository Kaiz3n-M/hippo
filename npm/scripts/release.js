'use strict';
// Before publishing a new version: node scripts/release.js 0.29.0 <folder>
// The folder holds all files of that GitHub release. Writes checksums.json and
// the version in package.json. Not part of the published package.
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const { fromTarGz } = require('../lib/archive');
const { TARGETS } = require('../lib/platform');

// The newest glibc version a 64-bit ELF program cannot start without: the
// version needs of its symbols, weak ones left out.
function glibcNeeded(elf) {
  const u16 = (at) => elf.readUInt16LE(at);
  const u32 = (at) => elf.readUInt32LE(at);
  const u64 = (at) => Number(elf.readBigUInt64LE(at));
  const sections = [];
  for (let i = 0; i < u16(0x3c); i += 1) {
    const at = u64(0x28) + i * u16(0x3a);
    sections.push({ type: u32(at + 4), offset: u64(at + 24), size: u64(at + 32), link: u32(at + 40) });
  }
  const text = (section, at) => {
    const from = sections[section].offset + at;
    return elf.toString('utf8', from, elf.indexOf(0, from));
  };
  const of = (type) => sections.find((s) => s.type === type);
  const need = of(0x6ffffffe);
  const versions = new Map();
  for (let at = need.offset; ; at += u32(at + 12)) {
    let aux = at + u32(at + 8);
    for (let i = u16(at + 2); i > 0; i -= 1) {
      versions.set(u16(aux + 6) & 0x7fff, text(need.link, u32(aux + 8)));
      aux += u32(aux + 12);
    }
    if (!u32(at + 12)) break;
  }
  const symbols = of(11);
  const indexes = of(0x6fffffff);
  let newest = [0, 0];
  for (let i = 0; i < symbols.size / 24; i += 1) {
    const weak = elf[symbols.offset + i * 24 + 4] >> 4 === 2;
    const found = /^GLIBC_(\d+)\.(\d+)/.exec(versions.get(u16(indexes.offset + i * 2) & 0x7fff) || '');
    if (weak || !found) continue;
    const version = [Number(found[1]), Number(found[2])];
    if (version[0] > newest[0] || (version[0] === newest[0] && version[1] > newest[1])) newest = version;
  }
  return newest.join('.');
}

function release(version, from) {
  const files = {};
  const glibc = {};
  for (const target of Object.values(TARGETS).sort()) {
    const name = `hippo-mem-v${version}-${target}`;
    const file = `${name}.${target.includes('windows') ? 'zip' : 'tar.gz'}`;
    const archive = fs.readFileSync(path.join(from, file));
    const sha = crypto.createHash('sha256').update(archive).digest('hex');
    const stated = fs.readFileSync(path.join(from, `${file}.sha256`), 'utf8').split(/\s+/)[0];
    if (sha !== stated) throw new Error(`${file} does not match its .sha256`);
    files[target] = sha;
    if (target.includes('linux')) glibc[target] = glibcNeeded(fromTarGz(archive, `${name}/hippo-mem`));
  }
  return { version, files, glibc };
}

if (require.main === module) {
  const [version, from] = process.argv.slice(2);
  if (!/^\d+\.\d+\.\d+$/.test(version || '') || !from) {
    throw new Error('usage: node scripts/release.js <version> <folder with the release files>');
  }
  const made = release(version, from);
  const root = path.join(__dirname, '..');
  const manifest = path.join(root, 'package.json');
  const text = fs.readFileSync(manifest, 'utf8').replace(/"version": "[^"]*"/, `"version": "${version}"`);
  fs.writeFileSync(manifest, text);
  fs.writeFileSync(path.join(root, 'checksums.json'), `${JSON.stringify(made, null, 2)}\n`);
  console.log(made);
}

module.exports = { glibcNeeded, release };
