import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { brotliDecompressSync, gunzipSync } from 'node:zlib';
import { preparePreviewAssets } from './preview-assets.mjs';

test('compression round-trips and only hashed assets get immutable caching', t => {
  const out = mkdtempSync(join(tmpdir(), 'gpui-assets-'));
  t.after(() => rmSync(out, { recursive: true, force: true }));
  mkdirSync(join(out, 'previews'));
  const wasm = join(out, 'previews/previews-abc123_bg.wasm');
  writeFileSync(wasm, 'example');
  writeFileSync(join(out, 'previews/index.html'), 'entry');
  preparePreviewAssets(out);
  assert.deepEqual(brotliDecompressSync(readFileSync(wasm + '.br')), readFileSync(wasm));
  assert.deepEqual(gunzipSync(readFileSync(wasm + '.gz')), readFileSync(wasm));
  const headers = readFileSync(join(out, '_headers'), 'utf8');
  assert.match(headers, /previews-abc123_bg.wasm\n  Cache-Control: .*immutable/);
  assert.doesNotMatch(headers, /index.html/);
});
