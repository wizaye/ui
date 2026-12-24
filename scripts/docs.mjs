import { execFileSync, spawn } from 'node:child_process';
import { existsSync, watch } from 'node:fs';
import { delimiter, dirname, join } from 'node:path';
import { loadRegistry, publish, root, web } from './registry.mjs';
import { preparePreviewAssets } from './preview-assets.mjs';

const mode = process.argv[2];
const env = { ...process.env };
const tools = join(root, 'target/tools');
const bin = join(tools, 'bin');
env.PATH = [bin, env.PATH].join(delimiter);

function run(cmd, args, cwd = root) {
  execFileSync(cmd, args, { cwd, env, stdio: 'inherit' });
}

function setup() {
  // A separate Homebrew rustc can shadow the rustup target used by Cargo.
  try {
    const rustc = execFileSync('rustup', ['which', 'rustc'], { cwd: root, encoding: 'utf8' }).trim();
    env.PATH = [dirname(rustc), env.PATH].join(delimiter);
    const targets = execFileSync('rustup', ['target', 'list', '--installed'], { cwd: root, encoding: 'utf8' });
    if (!targets.includes('wasm32-unknown-unknown')) run('rustup', ['target', 'add', 'wasm32-unknown-unknown']);
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
  if (!env.PATH.split(delimiter).some(p => existsSync(join(p, process.platform === 'win32' ? 'trunk.exe' : 'trunk')))) {
    console.log('Installing Trunk into target/tools for this workspace…');
    run('cargo', ['install', '--locked', '--root', tools, '--version', '0.22.3', 'trunk']);
  }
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
if (mode === 'dev' || mode === 'build') setup();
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
