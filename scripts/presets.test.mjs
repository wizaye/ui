import test from 'node:test';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { presetServer } from './presets.mjs';

const theme = {font:'mono',accent:'ec4899',radius:6,spacing:10,chart:'bar',add:['button','calendar']};
async function listen(path) {
  const server = presetServer(new Set(theme.add), undefined, path);
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  const url = 'http://127.0.0.1:'+server.address().port+'/api/presets';
  return {
    save: config=>fetch(url,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(config)}),
    load: id=>fetch(url+'/'+id),
    close: ()=>new Promise(resolve=>server.close(resolve)),
  };
}
test('preset ids are stable, immutable and persistent across server restarts', async t=>{
  const dir = mkdtempSync(join(tmpdir(),'gpui-preset-'));
  const path=join(dir,'presets.db');
  let api=await listen(path);
  t.after(async()=>{await api.close();rmSync(dir,{recursive:true,force:true});});
  const {id}=await (await api.save(theme)).json();
  assert.equal(id,'3ea8380a0ce7de691824c656');
  assert.equal((await (await api.save({...theme,add:['calendar','button','button']})).json()).id,id);
  assert.notEqual((await (await api.save({...theme,radius:0})).json()).id,id);
  await api.close();
  api=await listen(path);
  assert.deepEqual(await (await api.load(id)).json(),theme);
  assert.equal((await api.load('0'.repeat(24))).status,404);
});
test('preset API rejects unsupported data', async t=>{
  const api=await listen(':memory:');
  t.after(api.close);
  for(const patch of [{font:'unknown'},{radius:33},{accent:'#xyz'},{add:['missing']},{name:'private'}]){
    assert.equal((await api.save({...theme,...patch})).status,400);
  }
  assert.equal((await api.save('x'.repeat(9000))).status,413);
  assert.equal((await api.load('invalid')).status,400);
});

test('every bundled font survives a preset round trip', async t => {
  const api = await listen(':memory:');
  t.after(api.close);
  const catalog = JSON.parse(readFileSync(new URL('../crates/registry/fonts/catalog.json', import.meta.url)));
  for (const {id:font} of catalog) {
    const {id} = await (await api.save({...theme,font})).json();
    assert.equal((await (await api.load(id)).json()).font, font);
  }
});
