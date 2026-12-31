'use strict';
/*
 * Unit tests for the zepa-mcp npm launcher (bin/zepa-mcp.js).
 *
 * The launcher downloads a release zip, verifies its SHA256, and
 * extracts it with a hand-rolled unzip -- the riskiest code in the
 * package, and the part that must never run an unverified or
 * path-escaping binary. These tests cover that surface without any
 * network: platform mapping, checksum verification, and zip
 * extraction (stored/deflate, zip-slip, symlink, corrupt archives).
 *
 * Run: node --test 'npm/test/*.test.js'   (or: cd npm && npm test)
 * Node >= 18 (node:test), no dependencies.
 */
const test = require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const zlib = require('node:zlib');

const {
  platformAsset,
  expectedSha256,
  verifySha256,
  extractZip,
  crc32,
} = require('../bin/zepa-mcp.js');

// ------------------------------------------------------------ zip builder
// Minimal zip writer for fixtures: local headers + central directory
// + EOCD, stored (0) or deflate (8), like the release archives.
function buildZip(entries) {
  const locals = [];
  const centrals = [];
  let offset = 0;
  for (const entry of entries) {
    const name = Buffer.from(entry.name, 'utf8');
    const data = entry.data === undefined
      ? Buffer.alloc(0)
      : Buffer.isBuffer(entry.data) ? entry.data : Buffer.from(entry.data);
    const method = entry.method || 0;
    const compressed = method === 8 ? zlib.deflateRawSync(data) : data;
    const crc = entry.crcOverride !== undefined
      ? entry.crcOverride : crc32(data);
    const externalAttrs = entry.externalAttrs !== undefined
      ? entry.externalAttrs
      : ((entry.mode !== undefined ? entry.mode : 0o100644) << 16) >>> 0;

    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(method, 8);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(compressed.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(name.length, 26);
    locals.push(local, name, compressed);

    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt16LE(method, 10);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(compressed.length, 20);
    central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(name.length, 28);
    central.writeUInt32LE(externalAttrs, 38);
    central.writeUInt32LE(offset, 42);
    centrals.push(central, name);

    offset += local.length + name.length + compressed.length;
  }
  const centralDir = Buffer.concat(centrals);
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(entries.length, 8);
  eocd.writeUInt16LE(entries.length, 10);
  eocd.writeUInt32LE(centralDir.length, 12);
  eocd.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, centralDir, eocd]);
}

function tmpDir(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'zepa-mcp-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

// --------------------------------------------------------------- platform

test('platformAsset maps every shipped platform/arch', () => {
  assert.equal(platformAsset('linux', 'x64'), 'linux-x86_64');
  assert.equal(platformAsset('win32', 'x64'), 'windows-x86_64');
  assert.equal(platformAsset('darwin', 'arm64'), 'macos-arm64');
  assert.equal(platformAsset('darwin', 'x64'), 'macos-x86_64');
});

test('platformAsset rejects unsupported platform/arch', () => {
  for (const [platform, arch] of [
    ['linux', 'arm64'],
    ['win32', 'arm64'],
    ['freebsd', 'x64'],
    ['darwin', 'ia32'],
  ]) {
    assert.throws(
      () => platformAsset(platform, arch),
      /unsupported platform\/architecture/,
      platform + '/' + arch
    );
  }
});

// --------------------------------------------------------------- checksum

const ZIP_BYTES = Buffer.from('fake release zip bytes');
const ZIP_SHA = crypto.createHash('sha256').update(ZIP_BYTES).digest('hex');
const ASSET = 'zepa-mcp-v0.0.0-linux-x86_64.zip';

test('verifySha256 accepts a matching entry', () => {
  const sums = ZIP_SHA + '  ' + ASSET + '\n';
  assert.equal(verifySha256(ZIP_BYTES, sums, ASSET), ZIP_SHA);
});

test('verifySha256 handles binary-mode marker, CRLF, uppercase, paths', () => {
  const sums =
    'a'.repeat(64) + '  some-other-asset.zip\r\n' +
    ZIP_SHA.toUpperCase() + ' *dist/' + ASSET + '\r\n';
  assert.equal(verifySha256(ZIP_BYTES, sums, ASSET), ZIP_SHA);
  assert.equal(expectedSha256(sums, ASSET), ZIP_SHA);
});

test('verifySha256 refuses a mismatched digest', () => {
  const sums = 'b'.repeat(64) + '  ' + ASSET + '\n';
  assert.throws(
    () => verifySha256(ZIP_BYTES, sums, ASSET),
    /SHA256 mismatch[\s\S]*refusing to run unverified binary/
  );
});

test('verifySha256 refuses when the asset has no entry', () => {
  const sums = ZIP_SHA + '  a-different-asset.zip\n';
  assert.equal(expectedSha256(sums, ASSET), null);
  assert.throws(
    () => verifySha256(ZIP_BYTES, sums, ASSET),
    /no entry for .*refusing to run unverified binary/
  );
  assert.throws(() => verifySha256(ZIP_BYTES, '', ASSET), /no entry/);
});

test('expectedSha256 ignores malformed lines', () => {
  const sums = 'not a checksum line\n' + ZIP_SHA + '  ' + ASSET + '\n';
  assert.equal(expectedSha256(sums, ASSET), ZIP_SHA);
});

// ---------------------------------------------------------------- extract

test('extractZip extracts stored and deflated entries, nested dirs', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  const zip = buildZip([
    { name: 'zepa-mcp', data: 'binary-bytes', mode: 0o100755 },
    { name: 'docs/', data: '' },
    { name: 'docs/readme.txt', data: 'hello '.repeat(100), method: 8 },
  ]);
  extractZip(zip, dest);
  assert.equal(fs.readFileSync(path.join(dest, 'zepa-mcp'), 'utf8'),
    'binary-bytes');
  assert.equal(fs.readFileSync(path.join(dest, 'docs/readme.txt'), 'utf8'),
    'hello '.repeat(100));
  if (process.platform !== 'win32') {
    assert.equal(fs.statSync(path.join(dest, 'zepa-mcp')).mode & 0o777,
      0o755);
  }
});

test('extractZip refuses zip-slip entries outside the destination', (t) => {
  const root = tmpDir(t);
  const dest = path.join(root, 'out');
  for (const name of ['../evil.txt', 'a/../../evil.txt', '..\\evil.txt']) {
    const zip = buildZip([{ name, data: 'evil' }]);
    // On POSIX a backslash is a plain filename character, so that
    // entry stays inside dest; only assert refusal where the path
    // actually escapes.
    if (name.includes('\\') && process.platform !== 'win32') continue;
    assert.throws(() => extractZip(zip, dest),
      /outside destination/, name);
    assert.equal(fs.existsSync(path.join(root, 'evil.txt')), false, name);
  }
});

test('extractZip refuses symlink entries', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  const zip = buildZip([
    { name: 'link', data: '/etc/passwd', externalAttrs: (0o120777 << 16) >>> 0 },
  ]);
  assert.throws(() => extractZip(zip, dest), /refusing symlink/);
});

test('extractZip rejects a non-zip buffer', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  assert.throws(() => extractZip(Buffer.from('definitely not a zip'), dest),
    /not a zip file/);
  assert.throws(() => extractZip(Buffer.alloc(0), dest), /not a zip file/);
});

test('extractZip rejects a CRC32 mismatch (corrupt data)', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  const zip = buildZip([
    { name: 'zepa-mcp', data: 'real bytes', crcOverride: 0xdeadbeef },
  ]);
  assert.throws(() => extractZip(zip, dest), /CRC32 mismatch/);
});

test('extractZip rejects corrupt deflate data', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  const zip = buildZip([
    { name: 'zepa-mcp', data: 'x'.repeat(200), method: 8 },
  ]);
  // Flip bytes inside the compressed payload (after the 30-byte
  // local header + 8-byte name).
  const corrupt = Buffer.from(zip);
  for (let i = 38; i < 48; i++) corrupt[i] ^= 0xff;
  assert.throws(() => extractZip(corrupt, dest));
});

test('extractZip rejects unsupported compression methods', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  const zip = buildZip([{ name: 'zepa-mcp', data: 'bytes', method: 99 }]);
  assert.throws(() => extractZip(zip, dest),
    /unsupported zip compression method 99/);
});

test('extractZip rejects a truncated archive', (t) => {
  const dest = path.join(tmpDir(t), 'out');
  const zip = buildZip([{ name: 'zepa-mcp', data: 'bytes' }]);
  assert.throws(() => extractZip(zip.subarray(0, zip.length - 30), dest));
});

test('crc32 matches the known check value', () => {
  // CRC-32/ISO-HDLC check value for "123456789".
  assert.equal(crc32(Buffer.from('123456789')), 0xcbf43926);
  assert.equal(crc32(Buffer.alloc(0)), 0);
});
