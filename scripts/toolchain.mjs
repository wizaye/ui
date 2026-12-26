import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, dirname, join } from 'node:path';

// On Windows, Node forwards just one of Path/PATH to a subprocess.
export function toolEnvironment(source, bin, platform = process.platform) {
  const env = { ...source };
  if (platform === 'win32') {
    const keys = Object.keys(env).filter(key => key.toUpperCase() === 'PATH');
    const paths = keys.flatMap(key => env[key].split(';'));
    for (const key of keys) delete env[key];
    env.PATH = [...new Set([bin, ...paths].filter(Boolean))].join(';');
  } else {
    env.PATH = [bin, env.PATH].filter(Boolean).join(':');
  }
  return env;
}

export function trunkTarget(platform, cpu, glibc) {
  const arch = { arm64: 'aarch64', x64: 'x86_64' }[cpu];
  if (!arch) return null;
  if (platform === 'darwin') return arch + '-apple-darwin';
  if (platform === 'win32') return arch + '-pc-windows-msvc';
  if (platform === 'linux') return arch + '-unknown-linux-' + (glibc ? 'gnu' : 'musl');
  return null;
}

export function configureRust(root, env) {
  const windows = process.platform === 'win32';
  const exe = windows ? 'rustup.exe' : 'rustup';
  const cargoHome = env.CARGO_HOME || join(homedir(), '.cargo');
  const found = [...env.PATH.split(delimiter), join(cargoHome, 'bin')]
    .filter(Boolean).map(dir => join(dir, exe)).find(path => existsSync(path));
  if (!found) throw new Error('Install Rust from https://rustup.rs and reopen your terminal.');
  const read = (file, args) => execFileSync(file, args, { cwd: root, env, encoding: 'utf8' }).trim();
  const rustc = read(found, ['which', 'rustc']);
  // Cargo, build scripts and Trunk must all find the toolchain with the installed target.
  env.PATH = [dirname(rustc), env.PATH].join(delimiter);
  const host = read('rustc', ['-vV']).match(/^host: (.+)$/m)?.[1];
  if (windows && !host?.endsWith('-windows-msvc')) {
    throw new Error('Use the MSVC Rust toolchain in Developer PowerShell. See README.md#windows.');
  }
  if (process.platform === 'darwin') {
    // rust-objcopy from some rustup releases cannot locate its bundled LLVM library.
    const lib = join(dirname(dirname(rustc)), 'lib');
    if (existsSync(join(lib, 'libLLVM.dylib'))) {
      env.DYLD_FALLBACK_LIBRARY_PATH = [lib, env.DYLD_FALLBACK_LIBRARY_PATH].filter(Boolean).join(delimiter);
    }
  }
  return found;
}
