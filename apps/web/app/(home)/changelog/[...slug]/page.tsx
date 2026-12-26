import { changelogSource } from '@/lib/source';
import { getMDXComponents } from '@/components/mdx';
import { appName } from '@/lib/shared';
import { notFound } from 'next/navigation';
import type { Metadata } from 'next';

const dayFormat = new Intl.DateTimeFormat('en-US', {
  month: 'long',
  day: 'numeric',
  year: 'numeric',
  timeZone: 'UTC',
});

export function generateStaticParams() {
  return changelogSource.getPages().map((page) => ({ slug: page.slugs }));
}

export async function generateMetadata(props: PageProps<'/changelog/[...slug]'>): Promise<Metadata> {
  const { slug } = await props.params;
  const page = changelogSource.getPage(slug);
  if (!page) notFound();

  return {
    title: `${page.data.title} | Changelog | ${appName}`,
    description: page.data.description,
  };
}

export default async function ChangelogEntryPage(props: PageProps<'/changelog/[...slug]'>) {
  const { slug } = await props.params;
  const page = changelogSource.getPage(slug);
  if (!page) notFound();

  const MDX = page.data.body;

  return (
    <main className="mx-auto w-full max-w-3xl px-6 py-12 md:py-16">
      <header className="mb-8">
        <p className="mb-2 text-sm text-fd-muted-foreground">
          <a href="/changelog" className="hover:text-fd-foreground">
            Changelog
          </a>{' '}
          / {dayFormat.format(new Date(page.data.date))}
        </p>
        <h1 className="text-3xl font-semibold tracking-tight">{page.data.title}</h1>
        {page.data.description && (
          <p className="mt-2 text-fd-muted-foreground">{page.data.description}</p>
        )}
      </header>
      <article className="prose">
        <MDX components={getMDXComponents()} />
      </article>
    </main>
  );
}
