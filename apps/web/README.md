# GPUI UI documentation

Start with the [platform prerequisites](../../README.md#platform-setup) and [docs setup](../../README.md#local-documentation). On Windows use Developer PowerShell with the MSVC tools and Windows SDK installed. Run the following from the **repository root**.

```sh
pnpm install --frozen-lockfile
pnpm run setup
pnpm dev
```

The dev script builds the GPUI preview with Trunk and generates Fumadocs pages before starting Next.js. Running `next dev` directly skips these steps. Once dependencies are installed, `pnpm dev` and `pnpm build` also work inside this directory.

## Editing

| Change | Source |
| --- | --- |
| Introduction | [content/docs/index.mdx](content/docs/index.mdx) |
| Installation | [content/docs/installation.mdx](content/docs/installation.mdx) |
| Theming | [Theme guide](../../crates/registry/src/components/theme_toggle/guide.mdx) |
| Component guide, API, usage and section order | [Registry metadata](../../crates/registry/src/components/accordion/registry.json) |
| Live demo and its copyable Rust | [Demo expressions](../../crates/registry/src/components/accordion/demos) |
| Page generation and manual installation | [Registry publisher](../../scripts/registry.mjs) |
| Preview loading and frame lifecycle | [ComponentPreview](components/component-preview.tsx) |
| Browser theme bridge | [theme_sync.rs](../previews/src/theme_sync.rs) |

Edit the registry inputs. The generated component pages, primitive pages, public JSON and preview bundles are replaced during builds. The dev process restarts automatically when its generator modules change. See [Contributing](../../CONTRIBUTING.md) for the full workflow.

## Check the preview

Open [Accordion](http://localhost:3000/docs/components/accordion). Check rapid clicks, keyboard activation and the expanded layout on a narrow screen. Compare the main preview with `cargo run -p showcase -- accordion`. The main preview keeps its state while you scroll. Compact examples release their iframe away from the viewport and start fresh when you return. On a metered or slow connection, the page may show a manual load button.

Use [Theme Toggle](http://localhost:3000/docs/theming#theme-toggle) to check both directions of theme synchronization. The desktop control changes the GPUI global immediately. Only the WASM host communicates with the parent page. The docs and preview use [Geist](https://github.com/vercel/geist-font) under the [SIL Open Font License](public/fonts/OFL.txt).

## Production

Stop the dev server first. Set `SITE_URL` to the deployment origin if you need absolute social image URLs. In PowerShell set `$env:SITE_URL = "https://example.com"`. In a POSIX shell use `export SITE_URL=https://example.com`.

```sh
pnpm build
pnpm --filter web start
```

Use Node 22.13 or newer. The start command serves both `out` and the preset API on `PORT` (default 3000). The dev command connects the same API automatically. A static-only host needs to proxy `/api/presets` to this server. Keep a persistent writable volume for `GPUI_PRESET_DB` (default `.gpui-ui/presets.db` at the repository root). Use one service instance per database. Terminate HTTPS at your production proxy and apply per-client write limits.

`POST /api/presets` accepts validated theme choices and component names, canonicalizes them and returns the first 24 hexadecimal characters of the SHA-256 digest. `GET /api/presets/<id>` returns the immutable JSON. Never put secrets in a preset. The shared link is public.

 Check `/docs/components/accordion`, `/r/index.json` and `/r/calendar.json`. Keep preview HTML and registry JSON revalidatable. The build writes immutable cache rules for hashed JS and WASM in `out/_headers`. Apply equivalent rules if your host ignores that file. Configure content negotiation for the generated Brotli and gzip files or use CDN compression. Serve WebAssembly as `application/wasm`.
