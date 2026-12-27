import handler from 'serve-handler';
import { readFileSync } from 'node:fs';
import { presetServer } from '../../scripts/presets.mjs';

const items = JSON.parse(readFileSync(new URL('./out/r/index.json',import.meta.url),'utf8'));
const names = new Set(items.filter(i=>i.type==='component').map(i=>i.name));
const port = Number(process.env.PORT || 3000);
presetServer(names, (req,res)=>handler(req,res,{public:'out',cleanUrls:true})).listen(port,()=>{
  console.log('GPUI UI at http://localhost:'+port);
});
