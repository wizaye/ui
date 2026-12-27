import Link from 'next/link';

export const metadata = { title: 'Page not found | GPUI UI' };

export default function NotFound() {
  return <main className="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-5 px-6">
    <p className="font-mono text-sm text-fd-muted-foreground">GPUI UI / 404</p>
    <h1 className="text-4xl font-semibold tracking-tight">Page not found</h1>
    <p>The link may be out of date. Search the docs or browse the component library.</p>
    <nav className="flex gap-5 underline underline-offset-4">
      <Link href="/">Home</Link><Link href="/docs">Docs</Link><Link href="/components">Components</Link>
    </nav>
  </main>;
}
