'use strict';
// Reads one file out of a release archive (.tar.gz, or .zip for Windows),
// with what Node has: no dependencies, no tar or unzip program.
const zlib = require('node:zlib');

function fromTarGz(archive, wanted) {
  const tar = zlib.gunzipSync(archive);
  for (let at = 0; at + 512 <= tar.length; ) {
    const text = (from, length) => {
      const field = tar.subarray(at + from, at + from + length);
      const end = field.indexOf(0);
      return field.toString('utf8', 0, end < 0 ? length : end);
    };
    const name = text(0, 100);
    if (!name) break;
    const size = parseInt(text(124, 12).trim() || '0', 8);
    const type = text(156, 1);
    if (name === wanted && (type === '0' || type === '')) {
      return tar.subarray(at + 512, at + 512 + size);
    }
    at += 512 + Math.ceil(size / 512) * 512;
  }
  throw new Error(`the release file holds no ${wanted}`);
}

function fromZip(zip, wanted) {
  // The end record is in the last 22 bytes plus a comment of at most 65535.
  let end = zip.length - 22;
  while (end >= 0 && zip.readUInt32LE(end) !== 0x06054b50) end -= 1;
  if (end < 0) throw new Error('the release file is not a zip');
  let at = zip.readUInt32LE(end + 16);
  for (let i = zip.readUInt16LE(end + 10); i > 0; i -= 1) {
    const method = zip.readUInt16LE(at + 10);
    const packed = zip.readUInt32LE(at + 20);
    const nameLength = zip.readUInt16LE(at + 28);
    const next = at + 46 + nameLength + zip.readUInt16LE(at + 30) + zip.readUInt16LE(at + 32);
    // 7-Zip writes '/', other tools may write '\'.
    const name = zip.toString('utf8', at + 46, at + 46 + nameLength).replace(/\\/g, '/');
    if (name === wanted) {
      const local = zip.readUInt32LE(at + 42);
      const start = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28);
      const data = zip.subarray(start, start + packed);
      if (method === 0) return data;
      if (method === 8) return zlib.inflateRawSync(data);
      throw new Error(`the release file uses zip method ${method}`);
    }
    at = next;
  }
  throw new Error(`the release file holds no ${wanted}`);
}

module.exports = { fromTarGz, fromZip };
