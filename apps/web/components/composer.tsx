'use client';

import { ChoiceStrip } from './choice-strip';
import { useEffect, useState } from 'react';
import { ArrowRight, Check, ChevronDown, Code2, Copy, Link2, Palette, RotateCcw, Shuffle, X } from 'lucide-react';
import {catalog, loadFont} from '@/lib/fonts';
import registry from '@/public/r/index.json';
import { ComponentPreview } from './component-preview';
import { GetCode, type Design } from './get-code';
import { SampleCards } from './sample-cards';
import { colors, initial, presets } from '@/lib/studio-presets';
import s from './composer.module.css';

const controls = {
  radius: ['Radius', ['0','6','12','18']],
  spacing: ['Spacing', ['10','16','20']],
  chart: ['Chart', ['area','bar']],
} as const;

const optional = registry.filter(item => item.type === 'component');
const item=registry.find(entry=>entry.name==='block_dashboard')!;
export function Composer() {
  const [settings,set] = useState(initial);
  const [feedback,report] = useState('');
  const {font,accent,radius,spacing,chart} = settings;
  useEffect(() => {
    let active = true;
    loadFont(font)?.catch(() => { if (active) report('Could not load ' + font); });
    return () => { active = false; };
  }, [font]);
  const config = [font,accent,radius,spacing,chart].join(',');
  const [extra, include] = useState<string[]>([]);
  const [components, showComponents] = useState(false);
  const [dialog,show] = useState(false);
  const [preview,select]=useState('Examples');
  const [saved, store] = useState<{url:string; body:string}>();
  const [busy, wait] = useState('');
  const [filter, search] = useState('');
  const [warning, warn] = useState('');
  const [openInput, open] = useState(false);
  const [value,enter] = useState('');
  const body = JSON.stringify({font:catalog.find(face => face.name === font)!.id,accent,radius:Number(radius),spacing:Number(spacing),chart,add:[...extra].sort()});
  const url = saved?.body===body?saved.url:'';
  useEffect(() => {
    const params = new URLSearchParams(location.search);
    const id = params.get('preset');
    if (!id) {
      const style = params.get('style');
      if (style && Object.hasOwn(presets, style)) set(presets[style]);
      return;
    }
    if (!/^[a-f0-9]{24}$/.test(id)) {warn('Invalid preset ID. Check your shared link.');return;}
    const controller = new AbortController();
    wait('Loading preset…');
    fetch('/api/presets/'+id,{signal:controller.signal}).then(async response=>{
      if(!response.ok) throw Error();
      const config=await response.json();
      if(controller.signal.aborted) return;
      set({font:catalog.find(face => face.id === config.font)!.name,accent:config.accent,radius:String(config.radius),spacing:String(config.spacing),chart:config.chart});
      include(config.add);
      store({url:location.origin+'/create?preset='+id,body:JSON.stringify(config)});
    }).catch(()=>{if(!controller.signal.aborted) warn('Could not load this preset. Check the link or retry.');})
      .finally(()=>{if(!controller.signal.aborted) wait('');});
    return ()=>controller.abort();
  },[]);
  useEffect(()=>{
    report('');
    if (saved) history.replaceState(history.state,'',url || '/create');
  },[saved,url]);
  async function save(){
    wait('Saving…');
    warn('');
    try {
      const response=await fetch('/api/presets',{method:'POST',headers:{'Content-Type':'application/json'},body});
      if (!response.ok) throw Error();
      const {id}=await response.json();
      if (!/^[a-f0-9]{24}$/.test(id)) throw Error();
      store({url:location.origin+'/create?preset='+id,body});
    } catch {warn('Could not save your preset. Check the connection and try again.');}
    finally {wait('');}
  }
  async function share() {
    if (!url) return save();
    try {await navigator.clipboard.writeText(url);report('Link copied');}
    catch {report('Copy the address bar link.');}
  }
  function getCode(){
    show(true);
    if (!url && !busy) void save();
  }
  function shuffle(){
    const different=Object.values(presets).filter(p=>p.accent!==accent);
    set(different[Math.floor(Math.random()*different.length)]);
  }
  const presetName=Object.keys(presets).find(key=>Object.entries(settings).every(([k,v])=>presets[key][k as keyof Design]===v))||'Custom';
  const matches=optional.filter(entry=>entry.title.toLowerCase().includes(filter.trim().toLowerCase()));
  return <main className={s.studio}>
    <header className={s.bar}>
      <h1><Palette/> Studio</h1>
      <ChoiceStrip role="group" aria-label="Preview" className={s.tabs}>
        {['Examples','Dashboard'].map(label=><button key={label} aria-pressed={preview===label} onClick={()=>select(label)}>{label}</button>)}
      </ChoiceStrip>
      <div className={s.end}>
        <button className={s.share} disabled={!!busy} onClick={share} title={url?'Copy link':'Save a shareable preset'}><Link2/>{feedback|| (url?'Share':'Save')}</button>
        <button className={s.primary} disabled={!!busy} onClick={getCode}><Code2/> Get Code</button>
      </div>
    </header>
    {warning && !dialog && <p role="alert">{warning}</p>}
    <div className={s.workspace}>
      <aside inert={!!busy} className={s.rail}>
        <div className={s.choices}>
          <label className={s.field}>Preset
            <select value={presetName} onChange={e=>set(presets[e.target.value])}>
              {presetName==='Custom'&&<option disabled>Custom</option>}
              {Object.keys(presets).map(key=><option key={key}>{key}</option>)}
            </select><ChevronDown/>
          </label>
          <div className={s.colors}>
            <label>Accent <span>#{accent}</span><input type="color" aria-label="Custom accent" value={'#'+accent} onChange={e=>set({...settings,accent:e.target.value.slice(1)})}/></label>
            <div>{Object.entries(colors).map(([name,hex])=><button type="button" key={hex} title={name} aria-label={name} style={{background:'#'+hex}} aria-pressed={accent===hex} onClick={()=>set({...settings,accent:hex})}/>)}</div>
          </div>
          <label className={s.field}>Font
            <select value={font} onChange={e=>set({...settings,font:e.target.value})}>
              {['Sans','Mono'].map(group=><optgroup key={group} label={group}>
                {catalog.filter(face=>face.group===group).map(face=><option key={face.id}>{face.name}</option>)}
              </optgroup>)}
            </select><ChevronDown/>
          </label>
          {(Object.keys(controls) as (keyof typeof controls)[]).map(key=><label key={key} className={s.field}>
            {controls[key][0]}
            <select value={settings[key]} onChange={e=>set({...settings,[key]:e.target.value})}>
              {controls[key][1].map(v=><option value={v} key={v}>{key==='radius'||key==='spacing'?v+' px':v.charAt(0).toUpperCase()+v.slice(1)}</option>)}
            </select><ChevronDown/>
          </label>)}
          <button className={s.extra} aria-expanded={components} onClick={()=>showComponents(!components)}>Components ({extra.length}) {components?<X/>:<ArrowRight/>}</button>
        </div>
        <div className={s.railFoot}>
          {url && <button onClick={share} title="Copy link"><Copy/> {new URL(url).searchParams.get('preset')?.slice(0,12)}…</button>}
          <button onClick={()=>open(!openInput)}><Link2/> Open preset</button>
          {openInput&&<form onSubmit={e=>{
            e.preventDefault();
            const id=value.trim().match(/^(?:.*[?&]preset=)?([a-f0-9]{24})$/)?.[1];
            if(!id){warn('Enter a preset ID or share link.');return;}
            location.assign('/create?preset='+id);
          }}><input autoFocus aria-label="Preset ID or URL" value={value} placeholder="ID or link" onChange={e=>enter(e.target.value)}/><button aria-label="Load preset"><ArrowRight/></button></form>}
          <div><button onClick={shuffle}><Shuffle/> Shuffle</button><button aria-label="Reset theme" title="Reset theme" onClick={()=>{set(initial);include([]);search('');report('');warn('')}}><RotateCcw/></button></div>
        </div>
      </aside>
      <section className={s.canvas} aria-label="Design preview">
        {components && <aside className={s.drawer}>
          <header><strong>Include components</strong><button aria-label="Close component list" onClick={()=>showComponents(false)}><X/></button></header>
          <p>Copy extra source files into the app. The template already includes its dependencies.</p>
          <input type="search" placeholder="Find a component…" aria-label="Find a component" value={filter} onChange={e=>search(e.target.value)}/>
          <div>{matches.map(entry=><label key={entry.name}><input type="checkbox" checked={extra.includes(entry.name)} onChange={e=>include(e.target.checked?[...extra,entry.name]:extra.filter(name=>name!==entry.name))}/>{entry.title}</label>)}
          {!matches.length&&<p>No components found.</p>}</div>
          <button className={s.primary} onClick={()=>showComponents(false)}><Check/> Done</button>
        </aside>}
        {preview==='Examples'?<div className={s.samples}><SampleCards design={settings}/></div>:
          <ComponentPreview name={item.name} version={item.version!} height={item.previewHeight} design={config}/>}
      </section>
    </div>
    <p className={s.hint} role="status">{busy||'Get Code saves the style and component choices. Anyone with the link can open the preset.'}</p>
    {dialog&&<GetCode design={settings} url={url} busy={busy} error={warning} close={()=>show(false)} retry={save} count={extra.length}/>}
  </main>;
}
