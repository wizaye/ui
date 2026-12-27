import registry from '@/public/r/index.json';
import navigation from '@/content/docs/blocks/meta.json';
import { Gallery } from '@/components/block-viewer';

export const metadata = {
  title: 'Blocks | GPUI UI',
  description: 'Explore complete GPUI layouts, inspect the Rust source and install the blocks in your app.',
};

export default function Blocks() {
  const blocks = navigation.pages.map(slug => {
    const item = registry.find(entry => entry.name === 'block_' + slug);
    if (!item?.version || !item.previewHeight) throw new Error('Missing preview for ' + slug);
    return { name: item.name, title: item.title, description: item.description, height: item.previewHeight, version: item.version };
  });
  return (
    <main className="mx-auto w-full max-w-[1240px] px-4 pb-24 md:px-8">
      <header className="pt-12 pb-9 sm:pt-16">
        <h1 className="text-4xl font-semibold tracking-tight sm:text-5xl">Building blocks for GPUI</h1>
        <p className="mt-4 max-w-2xl text-base text-fd-muted-foreground">{metadata.description}</p>
      </header>
      <Gallery blocks={blocks} />
    </main>
  );
}
