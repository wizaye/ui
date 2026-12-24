import Link from 'next/link';
import { appName } from '@/lib/shared';

export const metadata = { title: appName };

export default function HomePage() {
  return (
    <main className="flex flex-1 flex-col items-center justify-center gap-5 px-6 text-center">
      <h1 className="text-4xl font-semibold tracking-tight">{appName}</h1>
      <p className="max-w-md text-fd-muted-foreground">
        Try native GPUI components in your browser, then copy the Rust source into your app.
      </p>
      <Link href="/docs" className="rounded-md bg-fd-primary px-4 py-2 text-fd-primary-foreground">
        Get started
      </Link>
    </main>
  );
}
