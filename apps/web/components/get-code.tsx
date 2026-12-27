'use client';

import { ChoiceStrip } from './choice-strip';
import { useEffect, useRef, useState } from 'react';
import { AppWindow, Check, ChevronRight, Copy, LayoutDashboard, MousePointer2, PanelLeft, PanelsTopLeft, Plus, X } from 'lucide-react';
import s from './get-code.module.css';

export type Design = { font:string; accent:string; radius:string; spacing:string; chart:string };
const templates = [
  ['dashboard','Dashboard',LayoutDashboard],
  ['single-window','Single window',AppWindow],
  ['multi-window','Multi-window',PanelsTopLeft],
  ['counter','Counter',Plus],
] as const;
const options = [
  ['pointer','Use pointer on buttons', MousePointer2],
  ['workspace','Create a Cargo workspace',PanelsTopLeft],
  ['rtl','Enable right-to-left layout',PanelLeft],
] as const;
const scopes = [
  ['full','Full preset','Apply the theme, fonts and missing components. Keep local component edits.'],
  ['theme','Theme only','Update the accent, corner radius, spacing and chart style.'],
  ['fonts','Fonts only','Update the typeface and bundle its font files.'],
] as const;

type Props = {
  design: Design; url:string; busy:string; error:string; close:()=>void;
  retry:()=>void; count:number;
};

export function GetCode({design,url,busy,error,close,retry,count}:Props) {
  const dialog=useRef<HTMLDialogElement>(null);
  const [mode, changeMode]=useState('New Project');
  const [project, rename]=useState('studio');
  const [template, choose]=useState('dashboard');
  const [scope, apply]=useState('full');
  const [flags,toggle]=useState<string[]>([]);
  const [tool,setTool]=useState('Cargo');
  const [prompt,ask]=useState(false);
  const [copied,setCopied]=useState('');
  const fresh=mode==='New Project', theme=mode==='Theme';
  const valid=!fresh || /^[a-zA-Z][a-zA-Z0-9_-]*$/.test(project) && !['test','build','deps','examples','incremental','gpui','gpui_platform'].includes(project);
  const cli=tool==='Cargo'?'cargo gpui-ui':'gpui-ui';
  const command=fresh?
    `${cli} init ${project} --preset "${url}" --template ${template}${flags.map(flag=>' --'+flag).join('')}`:
    `${cli} apply --preset "${url}"${scope==='full'?'':' --only '+scope}`;
  const code=theme?`use crate::primitives::theme::Design;

pub const THEME: Design = Design {
    font: "${design.font}",
    accent: 0x${design.accent},
    radius: ${design.radius}.0,
    spacing: ${design.spacing}.0,
    bars: ${design.chart==='bar'},
};

// In application startup, call cx.set_global(THEME);`:
    fresh && prompt?`Create a native Rust GPUI app called ${project} with the ${template} template. Run this command in the parent directory:\n\n${command}\n\nThen run cargo check inside ${project} and confirm the app starts with cargo run.`:command;
  const action=theme?'Theme':fresh&&prompt?'Prompt':'Command';
  const ready=theme || (!!url && valid);
  useEffect(()=>{
    const element=dialog.current!;
    element.showModal();
    return ()=>element.close();
  },[]);
  useEffect(()=>{
    if (!copied) return;
    const timer=setTimeout(()=>setCopied(''),1900);
    return ()=>clearTimeout(timer);
  },[copied]);
  async function copy(){
    try {await navigator.clipboard.writeText(code);setCopied(code);}
    catch {setCopied('error');}
  }
  return <dialog className={s.modal} ref={dialog} aria-label="Get Code" onCancel={close}
    onClick={e=>{if(e.target===e.currentTarget)close();}}>
    <div className={s.sheet}>
      <header className={s.head}>
        <ChoiceStrip className={s.tabs} role="group" aria-label="Project type">
          {['New Project','Existing Project','Theme'].map(item=><button key={item} aria-pressed={mode===item} onClick={()=>changeMode(item)}>{item}</button>)}
        </ChoiceStrip>
        <button aria-label="Close" onClick={close}><X/></button>
      </header>
      <div className={s.body} key={mode}>
        {fresh ? <>
          <label className={s.name}>Project name<input value={project} aria-invalid={!valid} spellCheck={false} onChange={e=>rename(e.target.value)}/></label>
          {!valid && <p role="alert">Choose a package name starting with a letter. Use letters, digits, hyphens or underscores.</p>}
          <fieldset><legend>Template</legend>
            <div className={s.grid}>{templates.map(([id,title,Icon])=><label key={id}>
              <input type="radio" name="template" value={id} checked={template===id} onChange={()=>choose(id)}/><Icon/>{title}
            </label>)}</div>
          </fieldset>
          <fieldset><legend>Options</legend>
            {options.map(([flag,title,Icon])=><label key={flag} className={s.option}>
              <Icon/>{title}<input type="checkbox" role="switch" checked={flags.includes(flag)}
                onChange={e=>toggle(e.target.checked?[...flags,flag]:flags.filter(v=>v!==flag))}/>
            </label>)}
          </fieldset>
          <p>Includes the template, theme, fonts{count ? `, ${count} extra component${count===1?'':'s'}` : ''} and required dependencies.</p>
        </> : theme ? <>
          <h2>Theme tokens</h2>
          <p>Copy the Rust values into a project that has the theme primitive. Register {design.font} before creating the first window.</p>
        </> : <>
          <h2>Apply preset</h2><p>Run inside your app. For the first setup, use Full preset.</p>
          <div className={s.scope}>{scopes.map(([id,title,help])=><label key={id}>
            <input type="radio" name="scope" checked={scope===id} onChange={()=>apply(id)}/>
            <span>{title}<small>{help}</small></span>
          </label>)}</div>
        </>}
      </div>
      <footer className={s.foot}>
        <div className={s.code}>
          <div>
            {theme ? <span>theme.rs</span>:<>
              {fresh&&<ChoiceStrip className={s.tabs} role="group" aria-label="Copy as">
                <button aria-pressed={prompt} onClick={()=>ask(true)}>Prompt</button>
                <button aria-pressed={!prompt} onClick={()=>ask(false)}>Command</button>
              </ChoiceStrip>}
              <ChoiceStrip className={s.tabs} role="group" aria-label="CLI">{['Cargo','gpui-ui'].map(t=><button key={t} aria-pressed={tool===t} onClick={()=>setTool(t)}>{t}</button>)}</ChoiceStrip>
            </>}
            {(!fresh || theme) && <button disabled={!ready} aria-label="Copy code" onClick={copy}><Copy/></button>}
          </div>
          <pre><code>{ready?code:busy || error || 'Choose a valid project name.'}</code></pre>
        </div>
        {copied==='error'&&<p role="alert">Select the code above and copy it manually.</p>}
        {error && !theme && !url ? <button className={s.copy} disabled={!!busy} onClick={retry}>Retry <ChevronRight/></button>:
          <button className={s.copy} disabled={!ready} onClick={copy}>{copied===code?<><Check/> Copied</>:'Copy '+action}</button>}
      </footer>
    </div>
  </dialog>;
}
