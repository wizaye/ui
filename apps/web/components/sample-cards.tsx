'use client';

import {useState, type CSSProperties} from 'react';
import {LayerStack} from './layer-stack';
import Link from 'next/link';
import {ArrowRight,ArrowUpRight,Check,ChevronDown,Command,Copy,Layers,Minus,Plus,SlidersHorizontal,SquareTerminal,Box} from 'lucide-react';
import type {Design} from './get-code';
import s from './sample-cards.module.css';

const data=[['Mon',34],['Tue',54],['Wed',46],['Thu',76],['Fri',59],['Sat',84],['Sun',66]] as const;
const groups=['Development','Staging','Production'];
const points=data.map(([,value],i)=>[20+i*40,120-value*1.2].join(',')).join(' L');
const tasks=['Build the application','Test keyboard controls','Publish release notes'];

export function SampleCards({design,home=false}:{design:Design;home?:boolean}){
  const [active,pick]=useState(5);
  const [variant,choose]=useState(0);
  const [title,name]=useState('');
  const [message,note]=useState('');
  const [sent,submit]=useState(false);
  const [count,step]=useState(2);
  const [done,tick]=useState([true,true,false]);
  const [copied,report]=useState(false);
  const [enabled,enable]=useState(true);
  const [fail,error]=useState(false);
  const command='cargo gpui-ui init studio';
  const variables = {
    '--corner':design.radius+'px','--pad':design.spacing+'px','--accent':'#'+design.accent,
    fontFamily:design.font==='Geist'?'var(--font-sans)':design.font==='Geist Mono'?'var(--font-mono)':`"${design.font}", sans-serif`,
  } as CSSProperties;
  return <div className={s.frame} style={variables}>
    <div className={s.cards}>
      <div className={s.stack}>
        <form className={s.card} onSubmit={e=>{e.preventDefault();submit(true)}}>
          <div className={s.row}>
            {['Button','Secondary','Outline'].map((label,i)=><button type="button" key={label} className={variant===i?s.solid:i===1?s.soft:s.outline} aria-pressed={variant===i} onClick={()=>choose(i)}>{label}{variant===i && <ArrowRight/>}</button>)}
          </div>
          <div className={s.field}><input placeholder="Name" aria-label="Name" value={title} onChange={e=>{name(e.target.value);submit(false)}}/><Command/></div>
          <textarea placeholder="Message" aria-label="Message" value={message} onChange={e=>{note(e.target.value);submit(false)}}/>
          <div className={s.field}><select aria-label="Environment" defaultValue="" onChange={()=>submit(false)}><option value="" disabled>Select environment</option>{groups.map(g=><option key={g}>{g}</option>)}</select><ChevronDown/></div>
          <div className={s.between}>
            <button type="button" className={s.clear} onClick={()=>enable(!enabled)} role="switch" aria-checked={enabled}><span className={s.toggle}/>Notifications</button>
            <button className={s.solid} type="submit">{sent?<><Check/> Saved</>:'Save changes'}</button>
          </div>
        </form>
        <section className={s.card}>
          <div className={s.between}><strong>Release checklist</strong><small>{done.filter(Boolean).length} of 3</small></div>
          <progress value={done.filter(Boolean).length} max={3} aria-label="Release progress"/>
          {tasks.map((task,i)=><label className={s.task} key={task}><input type="checkbox" checked={done[i]} onChange={()=>tick(done.map((v,index)=>index===i?!v:v))}/>{task}</label>)}
        </section>
      </div>
      <div className={s.stack}>
        <section className={s.card}>
          <div className={s.between}><strong>Build activity</strong><Link href="/docs/components/chart" aria-label="Chart documentation"><ArrowUpRight/></Link></div>
          <p>Successful builds this week</p>
          <div className={s.plot}>
            {design.chart==='area'&&<svg className={s.area} viewBox="0 0 280 120" preserveAspectRatio="none">
              <path d={'M'+points+' V120 H20Z'} fill="var(--accent)" opacity=".22"/>
              <path d={'M'+points} fill="none" stroke="var(--accent)" strokeWidth="2"/>
            </svg>}
            {data.map(([day,value],i)=><button type="button" key={day} aria-pressed={active===i} aria-label={day+', '+value+' builds'} onClick={()=>pick(i)} onMouseEnter={()=>pick(i)}>
              {design.chart==='bar'&&<span style={{height:value+'%'}}/>}<small>{day}</small>
            </button>)}
          </div>
          <div className={s.stats}><div><small>{data[active][0]} builds</small><b>{data[active][1]}</b></div><div><small>Weekly total</small><b>{data.reduce((sum,[,n])=>sum+n,0)}</b></div></div>
          <Link className={s.solid} href={home?'/create':'/docs/blocks/dashboard'}>{home?'Customize in Studio':'View dashboard'}<ArrowRight/></Link>
        </section>
        <section className={s.card}>
          <div className={s.between}><strong>Parallel builds</strong><SlidersHorizontal/></div>
          <p>Set how many jobs run at once.</p>
          <div className={s.between}><button className={s.outline} aria-label="Remove job" onClick={()=>step(count-1)} disabled={count===1}><Minus/></button><b>{count} jobs</b><button className={s.outline} aria-label="Add job" onClick={()=>step(count+1)} disabled={count===8}><Plus/></button></div>
          <input aria-label="Parallel builds" type="range" min="1" max="8" value={count} onChange={e=>step(+e.target.value)}/>
        </section>
      </div>
      <div className={s.stack}>
        <section className={s.card}>
          <LayerStack className={s.art}/>
          <div className={s.between}><strong>Native desktop starter</strong><Layers/></div>
          <p>Open a new window with GPUI and Rust.</p>
          <button className={s.cmd} onClick={async()=>{try{await navigator.clipboard.writeText(command);report(true);setTimeout(()=>report(false),1800)}catch{error(true)}}}><SquareTerminal/><code>{command}</code>{copied?<Check/>:<Copy/>}</button>
          {fail&&<small>Select and copy the command manually.</small>}
        </section>
        <section className={s.card}>
          <div className={s.between}><strong>Build artifacts</strong><Box/></div>
          {['macOS · arm64','Windows · x64','Linux · x64'].map((label,i)=><div className={s.between} key={label}><span>{label}</span><small>{['.dmg','.exe','.tar.gz'][i]}</small></div>)}
        </section>
      </div>
    </div>
  </div>
}
