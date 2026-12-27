import { createHash } from 'node:crypto';
import { readFileSync, mkdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { DatabaseSync } from 'node:sqlite';

const defaultPath = fileURLToPath(new URL('../.gpui-ui/presets.db', import.meta.url));
const catalog = JSON.parse(readFileSync(new URL('../crates/registry/fonts/catalog.json', import.meta.url), 'utf8'));
const fonts = new Set(catalog.map(face => face.id));
const fields = ['font','accent','radius','spacing','chart','add'];
const idPattern = /^[0-9a-f]{24}$/;

function normalize(value, components) {
  if (!value || typeof value !== 'object' || Object.keys(value).some(key => !fields.includes(key))) return;
  const {font, accent, radius, spacing, chart, add} = value;
  if (!fonts.has(font) || typeof accent !== 'string' || !/^[a-f0-9]{6}$/i.test(accent)
    || ![0,6,12,18].includes(radius) || ![10,16,20].includes(spacing) || !['area','bar'].includes(chart)
    || !Array.isArray(add) || add.length > 128 || !add.every(name => components.has(name))) return;
  return JSON.stringify({font,accent:accent.toLowerCase(),radius,spacing,chart,add:[...new Set(add)].sort()});
}

// The store lives outside the exported site. The ID identifies immutable canonical JSON.
export function presetServer(components, fallback, path = process.env.GPUI_PRESET_DB || defaultPath) {
  if (path !== ':memory:') mkdirSync(dirname(path), {recursive:true});
  const db = new DatabaseSync(path);
  db.exec('PRAGMA busy_timeout=3000; CREATE TABLE IF NOT EXISTS presets (id TEXT PRIMARY KEY, config TEXT NOT NULL)');
  const find = db.prepare('SELECT config FROM presets WHERE id = ?');
  const save = db.prepare('INSERT OR IGNORE INTO presets(id,config) VALUES(?,?)');
  let remaining = 600;
  const timer = setInterval(()=>{remaining=600;},60000).unref();
  const server = createServer(async (req,res)=>{
    const route = req.url.split('?')[0];
    const send = (code, value) => {
      res.writeHead(code,{'Content-Type':'application/json','Cache-Control':code===200?'public, max-age=31536000, immutable':'no-store'});
      res.end(value);
    };
    const fail = (code,error)=>send(code,JSON.stringify({error}));
    try {
      if (!route.startsWith('/api/presets')) {
        if (fallback) return await fallback(req,res);
        return fail(404,'Not found');
      }
      if (req.method === 'GET') {
        const id = route.slice('/api/presets/'.length);
        if (route !== '/api/presets/'+id || !idPattern.test(id)) return fail(400,'Invalid preset ID');
        const preset = find.get(id);
        return preset ? send(200,preset.config) : fail(404,'Preset not found');
      }
      if (req.method !== 'POST' || route !== '/api/presets') return fail(405,'Unsupported method');
      if (req.headers['content-type']?.split(';')[0] !== 'application/json') return fail(415,'Expected JSON');
      if (remaining-- <= 0) return fail(429,'Busy. Try again in a minute.');
      const chunks = [];
      let size = 0;
      for await (const chunk of req) {
        size += chunk.length;
        if (size > 8192) return fail(413,'Preset too large');
        chunks.push(chunk);
      }
      let data;
      try {data = JSON.parse(Buffer.concat(chunks).toString());}
      catch {return fail(400,'Invalid JSON');}
      const config = normalize(data,components);
      if (!config) return fail(400,'Unsupported theme settings or components');
      const id = createHash('sha256').update(config).digest('hex').slice(0,24);
      save.run(id,config);
      return send(201,JSON.stringify({id}));
    } catch (error) {
      console.error(error);
      if (!res.headersSent) fail(500,'Could not access the preset store');
      else res.destroy();
    }
  });
  server.on('close',()=>{clearInterval(timer);db.close();});
  return server;
}
