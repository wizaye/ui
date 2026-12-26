import assert from 'node:assert/strict';
import test from 'node:test';
import { toolEnvironment, trunkTarget } from './toolchain.mjs';

test('Windows preserves Cargo and SDK search paths under a single PATH', () => {
  const env = toolEnvironment({ Path: 'C:\\Cargo;C:\\Program Files\\SDK', PATH: 'C:\\Cargo', LIB: 'sdk' }, 'tools', 'win32');
  assert.deepEqual(env, { PATH: 'tools;C:\\Cargo;C:\\Program Files\\SDK', LIB: 'sdk' });
});

test('Unix prepends local tools without losing system paths', () => {
  for (const os of ['linux', 'darwin']) {
    assert.equal(toolEnvironment({ PATH: '/bin:/opt/bin' }, '/tools', os).PATH, '/tools:/bin:/opt/bin');
  }
});

test('prebuilt target matches the host architecture and libc', () => {
  assert.equal(trunkTarget('win32', 'x64'), 'x86_64-pc-windows-msvc');
  assert.equal(trunkTarget('darwin', 'arm64'), 'aarch64-apple-darwin');
  assert.equal(trunkTarget('linux', 'arm64', true), 'aarch64-unknown-linux-gnu');
  assert.equal(trunkTarget('linux', 'x64', false), 'x86_64-unknown-linux-musl');
  assert.equal(trunkTarget('linux', 'riscv64'), null);
});
