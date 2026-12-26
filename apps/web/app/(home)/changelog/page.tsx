import { changelogSource } from '@/lib/source';
import { appName } from '@/lib/shared';
import Link from 'fumadocs-core/link';

export const metadata = {
  title: `Changelog | ${appName}`,
  description: 'Follow changes to the GPUI components, CLI and documentation.',
};

const monthFormat = new Intl.DateTimeFormat('en-US', {
  month: 'long',
  year: 'numeric',
  timeZone: 'UTC',
});
const dayFormat = new Intl.DateTimeFormat('en-US', {
  month: 'short',
  day: 'numeric',
  year: 'numeric',
  timeZone: 'UTC',
});

export default function ChangelogPage() {
  const entries = changelogSource
    .getPages()
    .map((page) => ({
      url: page.url,
      title: page.data.title,
      description: page.data.description,
      date: new Date(page.data.date),
    }))
    .sort((a, b) => b.date.getTime() - a.date.getTime());

  const months = new Map<string, typeof entries>();
  for (const entry of entries) {
    const month = monthFormat.format(entry.date);
    const items = months.get(month);
    if (items) items.push(entry);
    else months.set(month, [entry]);
  }

  return (
    <main className="mx-auto w-full max-w-3xl px-6 py-12 md:py-16">
      <h1 className="text-3xl font-semibold tracking-tight">Changelog</h1>
      <p className="mt-2 mb-8 text-fd-muted-foreground">{metadata.description}</p>
      {Array.from(months, ([month, items]) => (
        <section key={month} className="mb-10">
          <h2 className="mb-3 text-sm font-medium text-fd-muted-foreground">{month}</h2>
          <ol className="flex flex-col">
            {items.map((entry) => (
              <li key={entry.url}>
                <Link
                  href={entry.url}
                  className="group flex items-baseline gap-4 border-b border-fd-border py-4"
                >
                  <time
                    dateTime={entry.date.toISOString()}
                    className="w-28 shrink-0 font-mono text-xs text-fd-muted-foreground"
                  >
                    {dayFormat.format(entry.date)}
                  </time>
                  <span className="min-w-0">
                    <span className="font-medium group-hover:text-fd-primary">
                      {entry.title}
                    </span>
                    {entry.description && (
                      <span className="mt-0.5 block truncate text-sm text-fd-muted-foreground">
                        {entry.description}
                      </span>
                    )}
                  </span>
                </Link>
              </li>
            ))}
          </ol>
        </section>
      ))}
    </main>
  );
}
