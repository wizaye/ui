'use client';

import {useState} from 'react';

export function LayerStack({className}:{className:string}) {
  const [expanded,expand]=useState(true);
  return (
    <button className={className} aria-label="Separate the window layers" aria-pressed={expanded} onClick={()=>expand(!expanded)}>
      <svg viewBox="0 0 300 200" fill="none" aria-hidden>
        {([2,1,0]).map(i=><g key={i} style={{transform:'translateY('+(i-1)*(expanded?31:6)+'px)'}}>
          <path d="M43 94 137 47Q150 40 163 47L257 94Q269 101 257 108L163 155Q150 162 137 155L43 108Q31 101 43 94Z" fill="var(--tile)" stroke="currentColor" strokeWidth="1.5"/>
          {Array.from({length:12},(_,j)=><path key={j} d={`M${52+j*8} ${98+j*4}l98 -49`} opacity={i ? .13 : .07} stroke="currentColor"/>)}
          <path d="M50 98 143 51Q150 48 157 51L250 98Q257 102 250 105L157 152Q150 155 143 152L50 105Q43 102 50 98Z" fill={i===0?'currentColor':'var(--tile)'} stroke="currentColor" strokeWidth="1"/>
          {!i&&<text transform="matrix(.91 -.455 .91 .455 150 101)" textAnchor="middle" y="14" fontFamily="var(--font-mono)" fontSize="42" fontWeight="700" letterSpacing="-2" fill="var(--tile)">GPUI</text>}
        </g>)}
      </svg>
    </button>
  );
}
