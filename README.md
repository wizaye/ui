# GPUI UI

GPUI UI is a collection of Rust components for GPUI 0.3. Try an example in
Fumadocs, inspect the implementation, then copy the source into your app.
The browser runs the same Rust example as the desktop showcase, compiled to
WebAssembly (WASM).

## Run locally

Use Node.js 22 or newer, pnpm 10 (the workspace pins 10.18.1), and stable
Rust managed by rustup. Run these commands from the repository root.

```sh
pnpm install --frozen-lockfile
pnpm dev
```

Open the [Button page](http://localhost:3000/docs/components/button). If port
3000 is busy, use the address printed by Next.js. Click the button, then press
Enter while it has focus. The counter should increment both times.

**One command starts the full docs environment.** On first run, the script
adds the `wasm32-unknown-unknown` Rust target if missing and installs Trunk
under `target/tools` if it cannot find it on PATH. Allow a few minutes and
network access for the initial build. Once the preview, pages and JSON are
ready, the script starts Next.js. You can also run `pnpm dev` from `apps/web`.

## Add components to an app

Every component and primitive guide has **CLI** and **Manual** installation
tabs. The manual path includes the dependencies, module declarations and
copyable source files. The docs remember your last selection.

For automatic installation, run this once from the GPUI UI checkout.

```sh
cargo install --locked --path crates/cli
gpui-ui list
```

Then run the following from the directory containing your app's Cargo.toml.

```sh
gpui-ui add button badge theme_toggle
cargo check
```

The CLI installs shared primitives once, adds GPUI 0.3 if missing, and appends
missing module declarations to the standard Rust layout. It prefers
`src/lib.rs` over `src/main.rs`, reuses existing shared dependencies, and
refuses to overwrite a requested source file. Use Manual for custom paths
or inline modules. Reinstall the CLI to pick up changes to its bundled registry.

If you already copied an earlier theme, merge the `secondary`, `destructive`
and `destructive_hover` fields and both sets of values from
[theme.rs](crates/registry/src/primitives/theme/theme.rs) before using the new
Button or Badge. The CLI preserves existing theme files.

## Make a change

Keep the dev server running. All component sources live in
[crates/registry/src](crates/registry/src). The [GPUI component guide](crates/registry/GPUI_CONTEXT.md)
traces a button click from the control to the view and explains how the same
code runs on desktop and in the docs.

| To change | Edit |
| --- | --- |
| Colors, spacing or focus styling | [button.rs](crates/registry/src/components/button/button.rs) |
| Shared palette | [theme.rs](crates/registry/src/primitives/theme/theme.rs) |
| Counter state and preview layout | [example.rs](crates/registry/src/components/button/example.rs) |
| Description, API or dependencies | [registry.json](crates/registry/src/components/button/registry.json) |
| Demo variations | `demos/<id>.rs` next to each `registry.json` demo `id` |
| Getting started guide | [index.mdx](apps/web/content/docs/index.mdx) |

Saving Rust code rebuilds the browser preview and resets its state. Metadata
edits regenerate the guide and JSON without recompiling Rust. To compare the
same example in a native window, run this in a second terminal.

```sh
cargo run -p showcase -- button
```

## Light and dark mode

Run the standalone GPUI switch with `cargo run -p showcase -- theme_toggle`.
It uses the platform appearance initially. A manual change applies to the
current desktop session. In your app, render `theme_toggle("appearance", cx)`
and read `Theme::current(cx).palette()` to style each view.

The [Theme Toggle guide](http://localhost:3000/docs/components/theme_toggle)
embeds the same Rust example. Changing either the embedded switch or the
Fumadocs sidebar switch updates both. Only the preview host communicates
with the browser. Desktop code has no dependency on Fumadocs.

The docs and WASM previews use [Geist](https://github.com/vercel/geist-font)
under the [SIL Open Font License](apps/web/public/fonts/OFL.txt). Desktop
components inherit the application's font.

See [Contributing](CONTRIBUTING.md) for a complete component example, local
checks and troubleshooting. The experimental CLI is separate from this workflow.

## Build and serve locally

Stop the dev server with Ctrl+C before building so both processes don't
write to the same preview directory.

```sh
pnpm build
pnpm --filter web start
```

The first command exports the site, optimized WASM and registry to
`apps/web/out`. The second serves that directory. Use the server's printed URL
to inspect these paths.

| Path | Contents |
| --- | --- |
| `/docs/components/button` | Interactive demo, installation, example, API and source |
| `/docs/components/badge` | Status labels and variants |
| `/r/index.json` | Registry entries and download URLs |
| `/r/button.json` | Button metadata, example and Rust files in dependency order |

For deployment, serve the contents of `apps/web/out` at the site root.
Set `SITE_URL` to the public origin before building to include absolute social
preview image URLs.


## Preview delivery

The main preview loads within 200 pixels of the viewport and retains its state.
Individual examples load within 80 pixels and unload when they leave that
range, so scrolling away and back resets those examples.
Browsers reporting Save-Data or a 2G connection get a load button instead.
The preview occupies a fixed space while GPUI initializes, and a retry button
appears on startup failure or after 45 seconds.

All examples share one content-hashed WASM bundle. The production build
writes Brotli and gzip variants alongside the original WASM and JavaScript
in `apps/web/out/previews`. Configure your static host or CDN to negotiate
these files by `Accept-Encoding`, or enable equivalent edge compression.
Serve WASM with `Content-Type: application/wasm` and the corresponding
`Content-Encoding` when compressed.

The generated `out/_headers` file sets a one-year immutable cache policy on
the hashed files for hosts that support it. On other hosts, apply equivalent
rules. Keep the preview HTML and registry JSON revalidatable. Check the
deployed site's network panel to verify compression and cache hits.
