import { llms, loader } from 'fumadocs-core/source';
import { docsRoute } from './shared';
import { defineCollections, defineDocs } from 'fumadocs-mdx/macro';
import { metaSchema, pageSchema } from 'fumadocs-core/source/schema';
import { z } from 'zod';

const docs = defineDocs({
  dir: 'content/docs',
  docs: {
    schema: pageSchema,
  },
  meta: {
    schema: metaSchema,
  },
});

// See https://fumadocs.dev/docs/headless/source-api for more info
export const source = loader(docs.toFumadocsSource(), {
  baseUrl: docsRoute,
  plugins: [],
});

export const docsLlms = llms(source, {
  renderPage: async (page) => `# ${page.data.title} (${page.url})

${await page.data.getText('processed')}`,
  // link to the files under `/llms.mdx`
  renderUrl: (item) => (/^\/.*\.(md|txt)$/.test(item.url) ? `/llms.mdx${item.url}` : item.url),
});

const changelog = defineCollections({
  type: 'doc',
  dir: 'content/changelog',
  // the timeline renders every entry, so load them upfront
  async: false,
  schema: pageSchema.extend({
    date: z.iso.date().or(z.date()),
  }),
});

export const changelogSource = loader(changelog.toFumadocsSource(), {
  baseUrl: '/changelog',
});
