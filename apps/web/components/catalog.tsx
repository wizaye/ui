'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowRight } from 'lucide-react';
import registry from '@/public/r/index.json';
import { ComponentPreview } from './component-preview';
import { ChoiceStrip } from './choice-strip';
import styles from './studio.module.css';

const entries = registry.filter(item => item.type === 'component' && !item.section && item.name !== 'theme_toggle');

export function Catalog() {
  const [query, search] = useState('');
  const [selected, select] = useState('button');
  const filtered = entries.filter(item => item.title.toLowerCase().includes(query.trim().toLowerCase()));
  const item = filtered.find(item => item.name === selected) ?? filtered[0];
  return <section className={styles.catalog} aria-label="Component explorer">
    <aside>
      <input type="search" placeholder="Find a component…" aria-label="Find a component" value={query} onChange={e=>search(e.target.value)}/>
      <ChoiceStrip role="group" aria-label="Choose a component" key={query}>
        {filtered.map(entry=><button key={entry.name} onClick={()=>select(entry.name)}
          aria-pressed={entry.name===item.name}>{entry.title}</button>)}
      </ChoiceStrip>
    </aside>
    {item ? <article>
      <h2>{item.title}</h2><p>{item.description}</p>
      <div className={styles.canvas}>
        <ComponentPreview name={item.name} version={item.version!} height={item.previewHeight ?? 200}/>
      </div>
      <div className={styles.actions}>
        <code>gpui-ui add {item.name}</code>
        <Link href={'/docs/components/'+item.name}>{item.title} docs <ArrowRight size={15}/></Link>
      </div>
    </article> : <p role="status">No components found. Try a shorter name.</p>}
  </section>;
}
