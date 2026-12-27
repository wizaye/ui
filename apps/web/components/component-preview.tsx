'use client';

import { useTheme } from 'fumadocs-ui/provider/base';
import { useEffect, useRef, useState } from 'react';
import { loadFont } from '@/lib/fonts';
import { flushSync } from 'react-dom';

type Props = { name: string; version: string; compact?: boolean; height?: number; design?: string };
type Status = 'waiting' | 'manual' | 'loading' | 'ready' | 'error';

export function ComponentPreview(props: Props) {
  return <Preview key={`${props.name}-${props.version}`} {...props} />;
}

function Preview({ name, version, compact, height, design }: Props) {
  const container = useRef<HTMLDivElement>(null);
  const sentFonts = useRef(new Set<string>());
  const frame = useRef<HTMLIFrameElement>(null);
  const { resolvedTheme, setTheme } = useTheme();
  const previewTheme = useRef<string | undefined>(undefined);
  const [status, setStatus] = useState<Status>('waiting');
  const active = status === 'loading' || status === 'ready';

  useEffect(() => {
    const { connection } = navigator as Navigator & {
      connection?: { saveData?: boolean; effectiveType?: string };
    };
    if (connection?.saveData || connection?.effectiveType?.includes('2g')) {
      setStatus('manual');
      return;
    }
    if (!('IntersectionObserver' in window)) {
      setStatus('loading');
      return;
    }
    const observer = new IntersectionObserver(entries => {
      const entry = entries[entries.length - 1];
      if (entry.isIntersecting) {
        if (!compact) observer.disconnect();
        setStatus(current => current === 'waiting' ? 'loading' : current);
      } else if (compact) {
        // A long guide should only keep nearby GPUI canvases alive.
        setStatus(current => current === 'error' ? current : 'waiting');
      }
    }, { rootMargin: compact ? '80px' : '200px' });
    observer.observe(container.current!);
    return () => observer.disconnect();
  }, [compact]);

  useEffect(() => {
    if (status !== 'loading') return;
    const timer = window.setTimeout(() => setStatus('error'), 45000);
    return () => window.clearTimeout(timer);
  }, [status]);

  useEffect(() => {
    const iframe = frame.current;
    if (!active || !iframe) return;
    const origin = window.location.origin;

    let disposed = false;
    async function sendDesign() {
      if (!design) return;
      const family = design.split(',')[0];
      const request = loadFont(family);
      if (request && !sentFonts.current.has(family)) {
        const bytes = await request;
        if (disposed) return;
        if (!sentFonts.current.has(family)) {
          iframe?.contentWindow?.postMessage(new Uint8Array(bytes), origin);
          sentFonts.current.add(family);
        }
      }
      iframe?.contentWindow?.postMessage('gpui:design:' + design, origin);
    }
    function sendTheme() {
      sendDesign().catch(() => { if (!disposed) setStatus('error'); });
      if (resolvedTheme === 'light' || resolvedTheme === 'dark') {
        previewTheme.current = resolvedTheme;
        iframe?.contentWindow?.postMessage(`gpui:${resolvedTheme}`, origin);
      }
    }

    function receive(event: MessageEvent) {
      if (event.origin !== origin || event.source !== iframe?.contentWindow) return;
      switch (event.data) {
        case 'gpui:ready': sentFonts.current.clear(); sendTheme(); break;
        case 'gpui:painted': setStatus('ready'); break;
        case 'gpui:error': setStatus('error'); break;
      }
    }

    function onToggle(event: Event) {
      const mode = event.type === 'gpui:dark' ? 'dark' : 'light';
      // GPUI already applied this mode. Commit the docs before paint and
      // skip sending the same selection back through the WASM event loop.
      previewTheme.current = mode;
      flushSync(() => setTheme(mode));
    }


    window.addEventListener('message', receive);
    iframe.addEventListener('gpui:light', onToggle);
    iframe.addEventListener('gpui:dark', onToggle);
    if (design || previewTheme.current !== resolvedTheme) sendTheme();
    return () => {
      disposed = true;
      window.removeEventListener('message', receive);
      iframe.removeEventListener('gpui:light', onToggle);
      iframe.removeEventListener('gpui:dark', onToggle);
    };
  }, [active, resolvedTheme, setTheme, design]);

  return (
    <div ref={container} style={{ height }} className={`not-prose relative flex items-center justify-center overflow-hidden bg-fd-background text-sm ${compact ? 'h-32' : 'h-48'}`}>
      {active && (
        <iframe
          ref={frame}
          src={previewUrl(name, version)}
          title={`${name.replace(/[\/_]/g, ' ')} preview`}
          className={`absolute inset-0 size-full ${status === 'ready' ? '' : 'pointer-events-none opacity-0'}`}
          tabIndex={status === 'ready' ? 0 : -1}
        />
      )}
      {(status === 'waiting' || status === 'loading') && (
        <span role="status" className="flex items-center gap-2 text-fd-muted-foreground">
          <span aria-hidden className="size-4 rounded-full border-2 border-fd-border border-t-fd-foreground motion-safe:animate-spin" />
          Loading preview…
        </span>
      )}
      {(status === 'manual' || status === 'error') && (
        <div className="flex flex-col items-center gap-3">
          {status === 'error' && <span role="alert">The preview couldn’t load.</span>}
          <button type="button" onClick={() => setStatus('loading')}
            className="cursor-pointer rounded-md bg-fd-primary px-4 py-2 text-fd-primary-foreground">
            {status === 'error' ? 'Retry preview' : 'Load interactive preview'}
          </button>
        </div>
      )}
    </div>
  );
}

export function previewUrl(name: string, version: string) {
  const base = process.env.NODE_ENV === 'production' ? '/previews/' : '/previews/index.html';
  return `${base}?component=${encodeURIComponent(name)}&v=${version}`;
}
