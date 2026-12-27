import styles from '@/components/studio.module.css';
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
    <main className={styles.page}>
      <header className={styles.intro}>
        <h1>Blocks</h1>
        <p>Try a full screen, inspect its Rust files and add it to your project.</p>
      </header>
      <Gallery blocks={blocks} />
    </main>
  );
}
