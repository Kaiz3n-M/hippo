'use strict';
// Which release file fits this computer. The names are those of
// .github/workflows/release.yml.

const TARGETS = {
  'darwin-arm64': 'aarch64-apple-darwin',
  'darwin-x64': 'x86_64-apple-darwin',
  'linux-arm64': 'aarch64-unknown-linux-gnu',
  'linux-x64': 'x86_64-unknown-linux-gnu',
  'win32-x64': 'x86_64-pc-windows-msvc',
};

const BUILD =
  'Build it instead: cargo install --locked --git https://github.com/Kaiz3n-M/hippo-mem';

// The glibc of this system, or null without one (Alpine and other musl).
function systemGlibc() {
  if (process.platform !== 'linux') return null;
  return process.report.getReport().header.glibcVersionRuntime || null;
}

function older(have, need) {
  const [a, b] = [have, need].map((v) => v.split('.').map(Number));
  return a[0] < b[0] || (a[0] === b[0] && (a[1] || 0) < (b[1] || 0));
}

// The target for this computer, or an error that says what to do.
function target(release, platform = process.platform, arch = process.arch, glibc = systemGlibc()) {
  const key = `${platform}-${arch}`;
  const name = TARGETS[key];
  if (!name || !release.files[name]) {
    throw new Error(`no released binary for ${platform} ${arch}. ${BUILD}`);
  }
  const need = release.glibc && release.glibc[name];
  if (platform === 'linux') {
    if (!glibc) {
      throw new Error(`the released Linux binary needs glibc, which this system lacks. ${BUILD}`);
    }
    if (need && older(glibc, need)) {
      throw new Error(
        `the released ${release.version} binary needs glibc ${need} or newer, this system has ${glibc}. ${BUILD}`,
      );
    }
  }
  return name;
}

module.exports = { TARGETS, target };
