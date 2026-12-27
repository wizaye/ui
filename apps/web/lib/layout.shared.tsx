import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { appName } from './shared';

export function baseOptions(): BaseLayoutProps {
  return {
    links: [
      { text: 'Docs', url: '/docs', active: 'nested-url' },
      { text: 'Blocks', url: '/blocks' },
      { text: 'Changelog', url: '/changelog' },
    ],
    nav: {
      title: appName,
    },
  };
}
