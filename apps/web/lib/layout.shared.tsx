import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { Layers } from 'lucide-react';
import { appName } from './shared';

export function baseOptions(): BaseLayoutProps {
  return {
    githubUrl: 'https://github.com/wizaye/ui',
    links: [
      { text: 'Docs', url: '/docs', active: 'nested-url' },
      { text: 'Blocks', url: '/blocks' },
      { text: 'Studio', url: '/create' },
      { text: 'Changelog', url: '/changelog' },
    ],
    nav: {
      title: <span className="inline-flex items-center gap-2"><Layers size={19} strokeWidth={2.2}/>{appName}</span>,
    },
  };
}
