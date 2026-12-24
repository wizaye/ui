import { appendFileSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';

// Trunk names these files by content. The HTML entry must stay revalidatable.
export function preparePreviewAssets(out) {
  const dir = join(out, 'previews');
  const files = readdirSync(dir).filter(name => /^previews-[a-f0-9]+(?:_bg\.wasm|\.js)$/.test(name));
  if (!files.some(name => name.endsWith('.wasm'))) throw new Error('Missing preview WASM bundle');
  for (const name of files) {
    const path = join(dir, name);
    const source = readFileSync(path);
    const br = brotliCompressSync(source, { params: { [constants.BROTLI_PARAM_QUALITY]: 6 } });
    writeFileSync(path + '.br', br);
    writeFileSync(path + '.gz', gzipSync(source, { level: 9 }));
    console.log(`${name}: ${source.length} bytes, ${br.length} with Brotli`);
  }
  const headers = files.map(name =>
    `/previews/${name}\n  Cache-Control: public, max-age=31536000, immutable\n  Vary: Accept-Encoding\n`);
  appendFileSync(join(out, '_headers'), '\n' + headers.join('\n'));
}
