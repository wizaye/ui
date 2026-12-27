'use client';

import { ChoiceStrip } from './choice-strip';
import { useState } from 'react';
import s from './home.module.css';

import { workloads, type Result } from '@/lib/benchmarks';

function Measurement({value, max, unit}: {value:number; max:number; unit:string}) {
  return <td>
    {value.toLocaleString('en-US')}{unit}
    <div aria-hidden="true"><div style={{transform:'scaleX(' + value / max + ')',transformOrigin:'left'}}/></div>
  </td>;
}

export function Performance() {
  const [workload, select] = useState('Chat history');
  const rows = workloads[workload];
  const playback = workload === 'Video playback';
  const [gpui, tauri, electron] = rows;
  const saving = (other: Result, index: 1 | 2) =>
    Math.round(100 * (1 - gpui[index] / other[index])) + '%';
  const maxFirst = Math.max(...rows.map(row => row[1]));
  const maxMemory = Math.max(...rows.map(row => row[2]));

  return <section className={s.section} id="performance">
    <div className={s.intro}>
      <h2>Why GPUI?</h2>
      <p>GPUI renders directly on the GPU. Your app can display its first screen without starting a browser engine.</p>
      <div aria-live="polite" aria-atomic="true">
        {playback ? <p>During playback, Cap’s GPUI build used <strong>{saving(tauri, 2)} less memory than Tauri</strong> and {saving(electron, 2)} less than Electron. Cap also changed how video frames reach the screen.</p> :
          <p>In the {workload === 'Chat history' ? 'chat viewer' : 'minimal app'}, GPUI showed content in <strong>{saving(tauri, 1)} less time</strong> and used <strong>{saving(tauri, 2)} less memory</strong> than Tauri. Against Electron, those savings were {saving(electron, 1)} and {saving(electron, 2)}.</p>}
      </div>
    </div>
    <figure className={s.chart}>
      <ChoiceStrip role="group" aria-label="Benchmark workload">
        {Object.keys(workloads).map(name =>
          <button key={name} aria-pressed={workload === name} onClick={()=>select(name)}>{name}</button>)}
      </ChoiceStrip>
      <table aria-label={workload + ' results, lower is better'}>
        <thead><tr><th>Framework</th><th>{playback ? 'CPU usage' : 'First content'}</th><th>Memory</th></tr></thead>
        <tbody>{rows.map(([name, first, memory]) =>
          <tr key={name}>
            <th scope="row">{name}</th>
            <Measurement value={first} max={maxFirst} unit={playback ? '%' : ' ms'}/>
            <Measurement value={memory} max={maxMemory} unit=" MiB"/>
          </tr>)}</tbody>
      </table>
      <figcaption>Lower is better. {playback ?
        <>Cap played the same recording on an M4 Max, with four runs per release build after warmup. CPU measures load during playback. <a href="https://cap.so/blog/rebuilding-cap-in-gpui">Cap’s results ↗</a></> :
        <>Time to first visible content and settled memory, measured separately on an M4 Mac. Medians of ten launches with warm caches, September 2026. {workload === 'Chat history' && 'The author used a personal chat archive. '}<a href="https://github.com/LegendApp/framework-benchmarks">LegendApp results ↗</a></>}
      </figcaption>
    </figure>
  </section>;
}
