'use client';

import { ChoiceStrip } from './choice-strip';
import Link from 'next/link';
import dynamic from 'next/dynamic';
import { useEffect, useState } from 'react';
import { ComponentPreview, previewUrl } from './component-preview';
import styles from './block-viewer.module.css';

const Rust = dynamic(() => import('fumadocs-ui/components/dynamic-codeblock').then(m => m.DynamicCodeBlock),
  { loading: () => <p role="status">Highlighting Rust…</p> });

type Block = { name: string; title: string; description: string; version: string; height: number };
type Source = { path: string; content: string };

const paths = {
  desktop: 'M3 4h18v13H3z M12 17v4 M8 21h8',
  tablet: 'M5 3h14v18H5z M11 18h2',
  phone: 'M7 2h10v20H7z M11 19h2',
  refresh: 'M20 11a8 8 0 1 0-2 6 M20 4v7h-7',
  copy: 'M9 9h11v12H9z M15 6V3H4v12h2',
  check: 'M5 12l4 4L19 6',
  expand: 'M14 4h6v6 M20 4l-9 9 M10 5H4v15h15v-6',
};
function Icon({ name }: { name: keyof typeof paths }) {
  return <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden><path d={paths[name]} /></svg>;
}

function SourceBrowser({ name, version }: Pick<Block, 'name' | 'version'>) {
  const [files, setFiles] = useState<Source[]>([]);
  const [selected, select] = useState(0);
  const [error, setError] = useState(false);
  const [attempt, retry] = useState(0);
  useEffect(() => {
    const controller = new AbortController();
    setError(false);
    fetch('/r/' + name + '.json?v=' + version, { signal: controller.signal })
      .then(async response => {
        if (!response.ok) throw new Error();
        const item = await response.json();
        if (item.name !== name || !item.files?.length) throw new Error();
        setFiles([...item.files].reverse().concat({ path: 'example.rs', content: item.example }));
      }).catch(() => { if (!controller.signal.aborted) setError(true); });
    return () => controller.abort();
  }, [name, version, attempt]);
  if (error) return <button onClick={() => retry(attempt + 1)}>Retry loading source</button>;
  if (!files.length) return <p role="status">Loading Rust files…</p>;
  return (
    <div className={styles.source}>
      <div className={styles.files} aria-label="Rust files">
        {files.map((file, i) => <button key={file.path} title={file.path} aria-pressed={i === selected} onClick={() => select(i)}>{file.path.split('/').pop()}</button>)}
      </div>
      <div className={styles.code} key={selected}>
        <div className={styles.path}>{files[selected].path}</div>
        <Rust lang="rust" code={files[selected].content} options={{themes: {light: 'github-light', dark: 'github-dark-default'}}}/>
      </div>
    </div>
  );
}

const widths = {desktop: '100%', tablet: '768px', phone: '390px'};
export function BlockViewer({ name, version, height, title, gallery = false }: Pick<Block,'name' | 'version' | 'height'> & {gallery?: boolean; title?: string}) {
  const [code, showCode] = useState(false);
  const [width, resize] = useState<keyof typeof widths>('desktop');
  const [generation, reset] = useState(0);
  const [copy, setCopy] = useState('Copy command');
  const command = 'gpui-ui add ' + name;
  async function copyCommand() {
    try { await navigator.clipboard.writeText(command); setCopy('Copied'); }
    catch { setCopy('Copy failed'); }
  }
  useEffect(() => {
    if (copy === 'Copy command') return;
    const timer = setTimeout(() => setCopy('Copy command'), 1800);
    return () => clearTimeout(timer);
  }, [copy]);
  return (
    <div className={styles.viewer + ' not-prose'}>
      <div className={styles.toolbar}>
        <ChoiceStrip className={styles.segment}>
          <button aria-pressed={!code} onClick={() => showCode(false)}>Preview</button>
          <button aria-pressed={code} onClick={() => showCode(true)}>Code</button>
        </ChoiceStrip>
        {title && <Link className={styles.caption} href={'/docs/blocks/' + name.slice(6)}>{title}</Link>}
        <div className={styles.tools}>
          {!code && <>
            <div className={styles.devices}>
              {(Object.keys(widths) as (keyof typeof widths)[]).map(key =>
                <button key={key} title={key + ' preview'} aria-label={key + ' preview'} aria-pressed={width === key} onClick={() => resize(key)}><Icon name={key}/></button>)}
            </div>
            <button aria-label="Refresh preview" title="Refresh preview" onClick={() => reset(generation + 1)}><Icon name="refresh"/></button>
            <a aria-label="Open preview in new tab" title="Open preview in new tab" href={previewUrl(name, version)} target="_blank" rel="noreferrer"><Icon name="expand"/></a>
          </>}
        </div>
        <button className={styles.command} onClick={copyCommand} title={copy} aria-label={copy}>
          <span>{command}</span><Icon name={copy === 'Copied' ? 'check' : 'copy'}/>
          <span className="sr-only" role="status">{copy}</span>
        </button>
      </div>
      <div className={styles.stage} style={{height: code ? Math.max(height, 480) : height}}>
        <div inert={code} className={styles.frame} style={{maxWidth: widths[width]}}>
          <ComponentPreview key={generation} name={name} version={version} height={height} compact={gallery}/>
        </div>
        {code && <SourceBrowser name={name} version={version}/>}
      </div>
    </div>
  );
}

export function Gallery({ blocks }: { blocks: Block[] }) {
  const [category, setCategory] = useState('Featured');
  const groups: Record<string, string[]> = {
    Featured: ['dashboard','workspace','sidebar','login','signup'],
    Dashboard: ['dashboard','workspace','project_summary','task_list'],
    Sidebar: ['sidebar'], Login: ['login'], Signup: ['signup'],
  };
  return <>
    <ChoiceStrip className={styles.categories} id="browse">
      {Object.keys(groups).map(key => <button key={key} aria-pressed={key === category} onClick={() => setCategory(key)}>{key}</button>)}
    </ChoiceStrip>
    {blocks.filter(item => groups[category].includes(item.name.slice(6))).map(block =>
      <section key={block.name} className={styles.entry} id={block.name}>
        <h2 className="sr-only">{block.title}</h2>
        <BlockViewer {...block} title={block.description} gallery/>
      </section>)}
  </>;
}
