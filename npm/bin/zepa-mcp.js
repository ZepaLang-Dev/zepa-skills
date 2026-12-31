#!/usr/bin/env node
'use strict';
/*
 * zepa-mcp npm wrapper.
 *
 * On first run, downloads the matching zepa-mcp binary zip from the
 * ZepaLang-Dev/zepa-skills GitHub release, verifies it against the
 * release SHA256SUMS.txt, extracts it (built-in minimal unzip: stored +
 * deflate entries, CRC32 checked, no dependencies) into a per-version
 * cache, then spawns the binary inheriting stdio.
 *
 * stdout belongs to the MCP protocol: every wrapper message goes to stderr.
 *
 * Env:
 *   ZEPA_MCP_BIN        path to a zepa-mcp binary to run directly
 *                       (skips download; a .js path is run with node,
 *                       a .bat/.cmd path through the shell)
 *   ZEPA_MCP_CACHE_DIR  override the cache root
 *                       (default: ~/.cache/zepa-mcp, %LOCALAPPDATA%\zepa-mcp
 *                       on Windows); the version is appended
 */
const fs = require('fs');
const os = require('os');
const path = require('path');
const https = require('https');
const crypto = require('crypto');
const zlib = require('zlib');
const { spawn } = require('child_process');

const VERSION = require('../package.json').version;
const RELEASE_BASE =
  'https://github.com/ZepaLang-Dev/zepa-skills/releases/download/v' + VERSION;
const MAX_DOWNLOAD_BYTES = 100 * 1024 * 1024;

function log(msg) {
  process.stderr.write('[zepa-mcp] ' + msg + '\n');
}

function fail(msg) {
  log('error: ' + msg);
  process.exit(1);
}

// ---------------------------------------------------------------- platform

// platform/arch are parameters (defaulting to this process) so the
// mapping can be unit-tested without a Mac.
function platformAsset(platform, arch) {
  if (platform === undefined) platform = process.platform;
  if (arch === undefined) arch = process.arch;
  if (platform === 'darwin') {
    if (arch === 'arm64') return 'macos-arm64';
    if (arch === 'x64') return 'macos-x86_64';
  }
  if (arch === 'x64') {
    if (platform === 'linux') return 'linux-x86_64';
    if (platform === 'win32') return 'windows-x86_64';
  }
  throw new Error(
    'unsupported platform/architecture "' + platform + '/' + arch +
      '": zepa-mcp v' + VERSION +
      ' ships linux-x86_64, windows-x86_64, macos-arm64 and ' +
      'macos-x86_64 binaries. Build from source ' +
      '(https://github.com/ZepaLang-Dev/zepa-skills, cd mcp && ' +
      'cargo build --release) and set ZEPA_MCP_BIN.'
  );
}

function cacheDir() {
  let root = process.env.ZEPA_MCP_CACHE_DIR;
  if (!root) {
    if (process.platform === 'win32') {
      const base = process.env.LOCALAPPDATA || path.join(os.homedir(), 'AppData', 'Local');
      root = path.join(base, 'zepa-mcp');
    } else {
      root = path.join(os.homedir(), '.cache', 'zepa-mcp');
    }
  }
  return path.join(root, VERSION);
}

function binaryName() {
  return process.platform === 'win32' ? 'zepa-mcp.exe' : 'zepa-mcp';
}

// ---------------------------------------------------------------- download

function download(url, redirectsLeft) {
  if (redirectsLeft === undefined) redirectsLeft = 5;
  return new Promise((resolve, reject) => {
    const req = https.get(
      url,
      { headers: { 'User-Agent': 'zepa-mcp-npm/' + VERSION } },
      (res) => {
        if ([301, 302, 303, 307, 308].includes(res.statusCode) && res.headers.location) {
          res.resume();
          if (redirectsLeft <= 0) {
            reject(new Error('too many redirects downloading ' + url));
            return;
          }
          resolve(download(new URL(res.headers.location, url).toString(), redirectsLeft - 1));
          return;
        }
        if (res.statusCode !== 200) {
          res.resume();
          reject(new Error('GET ' + url + ' -> HTTP ' + res.statusCode));
          return;
        }
        const chunks = [];
        let total = 0;
        res.on('data', (chunk) => {
          total += chunk.length;
          if (total > MAX_DOWNLOAD_BYTES) {
            req.destroy(new Error('download exceeds ' + MAX_DOWNLOAD_BYTES + ' bytes: ' + url));
            return;
          }
          chunks.push(chunk);
        });
        res.on('end', () => resolve(Buffer.concat(chunks)));
        res.on('error', reject);
      }
    );
    req.setTimeout(120000, () => req.destroy(new Error('download timed out: ' + url)));
    req.on('error', reject);
  });
}

// Verify a downloaded zip against SHA256SUMS.txt content. Returns the
// verified hex digest; throws (refusing the binary) on a missing
// entry or a mismatch. Extracted from ensureBinary for unit tests.
function verifySha256(zip, sumsText, assetName) {
  const expected = expectedSha256(sumsText, assetName);
  if (!expected) {
    throw new Error(
      'SHA256SUMS.txt has no entry for ' + assetName +
        ' — refusing to run unverified binary'
    );
  }
  const actual = crypto.createHash('sha256').update(zip).digest('hex');
  if (actual !== expected) {
    throw new Error(
      'SHA256 mismatch for ' + assetName + '\n  expected ' + expected +
        '\n  got      ' + actual + '\n  refusing to run unverified binary'
    );
  }
  return actual;
}

function expectedSha256(sumsText, assetName) {
  for (const line of sumsText.split(/\r?\n/)) {
    const m = line.trim().match(/^([0-9a-fA-F]{64})\s+\*?(.+)$/);
    if (m && path.basename(m[2].trim()) === assetName) return m[1].toLowerCase();
  }
  return null;
}

// ------------------------------------------------------------ minimal unzip
// Node has no built-in unzip. Release zips are plain stored/deflate
// archives, so parse the central directory and inflate with zlib.

const CRC_TABLE = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c;
  }
  return table;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function extractZip(zip, destDir) {
  // End of central directory record: scan back over the optional comment.
  let eocd = -1;
  const minPos = Math.max(0, zip.length - 22 - 0xffff);
  for (let i = zip.length - 22; i >= minPos; i--) {
    if (zip.readUInt32LE(i) === 0x06054b50) { eocd = i; break; }
  }
  if (eocd < 0) throw new Error('not a zip file (no end-of-central-directory)');
  const count = zip.readUInt16LE(eocd + 10);
  let pos = zip.readUInt32LE(eocd + 16); // central directory offset
  if (count === 0xffff || pos === 0xffffffff) {
    throw new Error('zip64 archives are not supported by this wrapper');
  }

  fs.mkdirSync(destDir, { recursive: true });
  const destRoot = path.resolve(destDir);

  for (let entry = 0; entry < count; entry++) {
    if (zip.readUInt32LE(pos) !== 0x02014b50) {
      throw new Error('corrupt zip: bad central directory entry ' + entry);
    }
    const method = zip.readUInt16LE(pos + 10);
    const crc = zip.readUInt32LE(pos + 16);
    const compressedSize = zip.readUInt32LE(pos + 20);
    const nameLen = zip.readUInt16LE(pos + 28);
    const extraLen = zip.readUInt16LE(pos + 30);
    const commentLen = zip.readUInt16LE(pos + 32);
    const externalAttrs = zip.readUInt32LE(pos + 38);
    const localOffset = zip.readUInt32LE(pos + 42);
    const name = zip.toString('utf8', pos + 46, pos + 46 + nameLen);
    pos += 46 + nameLen + extraLen + commentLen;

    if (compressedSize === 0xffffffff || localOffset === 0xffffffff) {
      throw new Error('zip64 archives are not supported by this wrapper');
    }
    // Zip-slip guard: entry must stay inside destDir.
    const target = path.resolve(destRoot, name);
    if (target !== destRoot && !target.startsWith(destRoot + path.sep)) {
      throw new Error('refusing zip entry outside destination: ' + name);
    }
    if (name.endsWith('/')) {
      fs.mkdirSync(target, { recursive: true });
      continue;
    }
    // Symlink entries (unix file type 0o120000) are never needed here.
    if (((externalAttrs >>> 16) & 0o170000) === 0o120000) {
      throw new Error('refusing symlink zip entry: ' + name);
    }

    if (zip.readUInt32LE(localOffset) !== 0x04034b50) {
      throw new Error('corrupt zip: bad local header for ' + name);
    }
    const localNameLen = zip.readUInt16LE(localOffset + 26);
    const localExtraLen = zip.readUInt16LE(localOffset + 28);
    const dataStart = localOffset + 30 + localNameLen + localExtraLen;
    const compressed = zip.subarray(dataStart, dataStart + compressedSize);

    let data;
    if (method === 0) data = Buffer.from(compressed);
    else if (method === 8) data = zlib.inflateRawSync(compressed);
    else throw new Error('unsupported zip compression method ' + method + ' for ' + name);

    if (crc32(data) !== crc) throw new Error('CRC32 mismatch extracting ' + name);

    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.writeFileSync(target, data);
    const mode = (externalAttrs >>> 16) & 0o777;
    if (mode && process.platform !== 'win32') fs.chmodSync(target, mode);
  }
}

// ------------------------------------------------------------------- cache

async function ensureBinary() {
  const dir = cacheDir();
  const bin = path.join(dir, binaryName());
  if (fs.existsSync(bin)) return bin;

  const asset = 'zepa-mcp-v' + VERSION + '-' + platformAsset() + '.zip';
  const zipUrl = RELEASE_BASE + '/' + asset;
  const sumsUrl = RELEASE_BASE + '/SHA256SUMS.txt';
  log('first run: downloading ' + zipUrl);

  let zip, sums;
  try {
    [zip, sums] = await Promise.all([download(zipUrl), download(sumsUrl)]);
  } catch (err) {
    if (/HTTP 404/.test(err.message)) {
      fail(
        'release asset not found (HTTP 404): ' + zipUrl + '\n' +
          '  The v' + VERSION + ' release may not include a ' +
          platformAsset() + ' binary (macOS builds are best-effort and ' +
          'can be absent when a runner is unavailable). Check ' +
          'https://github.com/ZepaLang-Dev/zepa-skills/releases/tag/v' +
          VERSION + ', or build from source (cd mcp && cargo build ' +
          '--release) and set ZEPA_MCP_BIN.'
      );
    }
    throw err;
  }
  const actual = verifySha256(zip, sums.toString('utf8'), asset);
  log('SHA256 verified (' + actual.slice(0, 12) + '…)');

  // Extract beside the cache dir, then rename into place so a crashed or
  // concurrent first run never leaves a half-written binary behind.
  fs.mkdirSync(path.dirname(dir), { recursive: true });
  const tmp = dir + '.tmp-' + process.pid + '-' + crypto.randomBytes(4).toString('hex');
  try {
    extractZip(zip, tmp);
    const tmpBin = path.join(tmp, binaryName());
    if (!fs.existsSync(tmpBin)) {
      throw new Error(asset + ' did not contain ' + binaryName());
    }
    if (process.platform !== 'win32') fs.chmodSync(tmpBin, 0o755);
    try {
      fs.renameSync(tmp, dir);
    } catch (err) {
      // Another process won the race; its copy is equally verified.
      if (!fs.existsSync(bin)) throw err;
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  } catch (err) {
    fs.rmSync(tmp, { recursive: true, force: true });
    throw err;
  }
  log('installed to ' + bin);
  return bin;
}

// --------------------------------------------------------------------- run

function run(bin, args) {
  let command = bin;
  let commandArgs = args;
  let shell = false;
  if (/\.js$/i.test(bin)) {
    command = process.execPath;
    commandArgs = [bin].concat(args);
  } else if (/\.(bat|cmd)$/i.test(bin)) {
    shell = true;
  }
  const child = spawn(command, commandArgs, {
    stdio: 'inherit',
    env: process.env,
    shell,
  });

  const forward = (signal) => () => {
    try { child.kill(signal); } catch (_) { /* already gone */ }
  };
  for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {
    process.on(signal, forward(signal));
  }

  child.on('error', (err) => fail('could not start ' + bin + ': ' + err.message));
  child.on('exit', (code, signal) => {
    if (signal) {
      // Die the same way the child did, so callers see the real signal.
      for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.removeAllListeners(s);
      process.kill(process.pid, signal);
      // Fallback if the signal is somehow ignored.
      setTimeout(() => process.exit(1), 100).unref();
    } else {
      process.exit(code === null ? 1 : code);
    }
  });
}

async function main() {
  const args = process.argv.slice(2);
  const override = process.env.ZEPA_MCP_BIN;
  if (override) {
    run(override, args);
    return;
  }
  const bin = await ensureBinary();
  run(bin, args);
}

if (require.main === module) {
  main().catch((err) => fail(err && err.message ? err.message : String(err)));
}

module.exports = { platformAsset, VERSION, expectedSha256,
  verifySha256, extractZip, crc32 };
