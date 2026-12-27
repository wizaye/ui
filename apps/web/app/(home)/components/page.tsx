import { Catalog } from '@/components/catalog';
import styles from '@/components/studio.module.css';

export const metadata = { title: 'Components | GPUI UI' };

export default function Components() {
  return <main className={styles.page}>
    <header className={styles.intro}>
      <h1>Components</h1>
      <p>Try each control before adding its Rust source to your app.</p>
    </header>
    <Catalog/>
  </main>;
}
