import catalog from '@/public/typefaces/catalog.json';

export {catalog};
const loaded = new Map<string, Promise<ArrayBuffer>>();

export function loadFont(name: string) {
  const face = catalog.find(entry => entry.name === name);
  if (!face || face.id === 'geist' || face.id === 'mono') return;
  const cached = loaded.get(name);
  if (cached) return cached;
  const request = fetch('/typefaces/' + face.files[0]).then(async response => {
    if (!response.ok) throw new Error('Font unavailable');
    const bytes = await response.arrayBuffer();
    const fixed = ['spacemono', 'ibmplexmono'].includes(face.id);
    const font = new FontFace(name, bytes, {weight: fixed ? '400' : '100 900'});
    document.fonts.add(await font.load());
    return bytes;
  }).catch(error => {
    loaded.delete(name);
    throw error;
  });
  loaded.set(name, request);
  return request;
}
