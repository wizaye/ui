import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createWriteStream, existsSync, mkdirSync, readFileSync, rmSync, watch } from 'node:fs';
import { delimiter, dirname, join } from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { loadRegistry, publish, root, web } from './registry.mjs';
import { preparePreviewAssets } from './preview-assets.mjs';

const mode = process.argv[2];
const env = { ...process.env };
const tools = join(root, 'target/tools');
const bin = join(tools, 'bin');
env.PATH = [bin, env.PATH].join(delimiter);

const TRUNK_VERSION = '0.22.3';

function run(cmd, args, cwd = root) {
  execFileSync(cmd, args, { cwd, env, stdio: 'inherit' });
}

function trunkTarget() {
  const arch = { arm64: 'aarch64', x64: 'x86_64' }[process.arch];
  if (!arch) return null;
  if (process.platform === 'darwin') return `${arch}-apple-darwin`;
  if (process.platform === 'win32') return `${arch}-pc-windows-msvc`;
  if (process.platform === 'linux') {
    const gnu = Boolean(process.report?.getReport()?.header?.glibcVersionRuntime);
    return `${arch}-unknown-linux-${gnu ? 'gnu' : 'musl'}`;
  }
  return null;
}

// Prebuilt binaries avoid a 10-30 minute `cargo install` on first run.
async function installTrunkBinary() {
  const target = trunkTarget();
  if (!target) return false;
  const ext = process.platform === 'win32' ? 'zip' : 'tar.gz';
  const base = `https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-${target}`;
  const archive = join(tools, `trunk.${ext}`);
  console.log(`Downloading Trunk ${TRUNK_VERSION} for ${target}…`);
  const res = await fetch(`${base}.${ext}`, { redirect: 'follow' });
  if (!res.ok || !res.body) throw new Error(`Trunk download failed: HTTP ${res.status}`);
  await pipeline(Readable.fromWeb(res.body), createWriteStream(archive));
  const sum = await fetch(`${base}.${ext}.sha256`);
  const expected = (await sum.text()).trim().split(/\s+/)[0];
  const actual = createHash('sha256').update(readFileSync(archive)).digest('hex');
  if (actual !== expected) throw new Error('Trunk checksum mismatch');
  mkdirSync(bin, { recursive: true });
  execFileSync('tar', ['-xf', archive, '-C', bin]);
  rmSync(archive);
  return true;
}

// Node's spawn does not always resolve rustup the way a shell does on Windows.
function rustupCommand() {
  if (process.platform === 'win32') {
    try {
      const found = execFileSync('where.exe', ['rustup'], { cwd: root, encoding: 'utf8' })
        .trim()
        .split(/\r?\n/)
        .find(p => p && !p.endsWith('.cmd') && !p.endsWith('.bat'));
      if (found) return found;
    } catch {}
  }
  return 'rustup';
}

// Checks the rustc Cargo will actually use, not just rustup's bookkeeping.
function wasmTargetInstalled() {
  try {
    const libdir = execFileSync(
      'rustc', ['--print', 'target-libdir', '--target', 'wasm32-unknown-unknown'],
      { cwd: root, env, encoding: 'utf8' },
    ).trim();
    return existsSync(libdir);
  } catch {
    return false;
  }
}

async function setup() {
  const rustup = rustupCommand();
  // A separate Homebrew rustc can shadow the rustup target used by Cargo.
  try {
    const rustc = execFileSync(rustup, ['which', 'rustc'], { cwd: root, encoding: 'utf8' }).trim();
    env.PATH = [dirname(rustc), env.PATH].join(delimiter);
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
  if (!wasmTargetInstalled()) {
    try {
      run(rustup, ['target', 'add', 'wasm32-unknown-unknown']);
    } catch {
      throw new Error(
        'Could not install the wasm32-unknown-unknown Rust target.\n' +
        'Install Rust via rustup (https://rustup.rs), then run:\n' +
        '  rustup target add wasm32-unknown-unknown',
      );
    }
    if (!wasmTargetInstalled()) {
      throw new Error('wasm32-unknown-unknown is still missing after `rustup target add`');
    }
  }
  if (env.PATH.split(delimiter).some(p => existsSync(join(p, process.platform === 'win32' ? 'trunk.exe' : 'trunk')))) return;
  try {
    if (await installTrunkBinary()) return;
  } catch (error) {
    console.warn(`Prebuilt Trunk unavailable (${error.message}); building from source…`);
  }
  console.log('Installing Trunk into target/tools for this workspace…');
  run('cargo', ['install', '--locked', '--root', tools, '--version', TRUNK_VERSION, 'trunk']);
}

let compiledExamples;

function build(rebuildPreview = true) {
  const items = loadRegistry();
  if (mode === 'check') {
    console.log(`Validated ${items.length} registry entries`);
    return;
  }
  // New or renamed demos change the Rust dispatch table, even on a JSON-only edit.
  const examples = items.flatMap(item => [
    item.name, ...item.demos.map(demo => item.name + '/' + demo.id),
  ]).sort().join(',');
  if (mode !== 'registry' && (rebuildPreview || examples !== compiledExamples)) {
    run('trunk', ['build', ...(mode === 'build' ? ['--release'] : [])], join(root, 'apps/previews'));
    compiledExamples = examples;
  }
  publish(items);
  console.log('Published registry and documentation for', items.map(item => item.name).join(', '));
}

if (!['check', 'registry', 'dev', 'build'].includes(mode)) throw new Error('Expected check, registry, dev or build');
if (mode === 'dev' || mode === 'build') await setup();
build();

if (mode === 'dev' || mode === 'build') {
  const next = spawn(process.execPath, [join(web, 'node_modules/next/dist/bin/next'), mode], {
    cwd: web, env, stdio: 'inherit',
  });
  for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => next.kill(signal));
  next.on('exit', (code) => {
    if (code === 0 && mode === 'build') preparePreviewAssets(join(web, 'out'));
    process.exit(code ?? 1);
  });
  if (mode === 'dev') {
    let timer;
    let needsPreview = false;
    for (const dir of ['crates/registry', 'apps/previews']) {
      watch(join(root, dir), { recursive: true }, (_, file) => {
        if (file && !/\.(rs|json|toml|html)$/.test(file)) return;
        if (!file?.endsWith('.json')) needsPreview = true;
        clearTimeout(timer);
        timer = setTimeout(() => {
          try {
            build(needsPreview);
            needsPreview = false;
          }
          catch (error) { console.error(error.message); }
        }, 250);
      });
    }
  }
}
