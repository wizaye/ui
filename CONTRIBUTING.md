# Contributing to GPUI UI

## Start a local session

Follow [platform setup](README.md#platform-setup) first. For native component
work, run `cargo run -p showcase -- accordion`. For Fumadocs, follow
[local documentation setup](README.md#local-documentation) and run `pnpm run setup` to check both targets. Keep `pnpm dev` running while editing. Use a second terminal at the repository root for checks.
No global CLI installation is needed.

On Windows, use **Developer PowerShell for Visual Studio**. Check
`where.exe link.exe` and `rustc -vV` before the first build. When opening a
second terminal, use the same environment. See the
[Windows checklist](README.md#windows) if either tool is missing.

For a quick check, change the visible label in the [button example](crates/registry/src/components/button/example.rs).
Save and wait for the terminal to report that it published the registry.
The [open preview](http://localhost:3000/docs/components/button) should show the
new label beside the arrow button. Undo the temporary change when you're done.

## Choose where the change belongs

See the [GPUI component guide](crates/registry/GPUI_CONTEXT.md) for state
ownership, focus, accessibility, theme updates and differences between the
official examples and the GPUI version in our lockfile.

- **Primitives** share behavior across components, such as the [theme](crates/registry/src/primitives/theme/theme.rs).
- **Components** own their appearance and interaction. Use GPUI's built-in
  click, focus and accessibility methods directly.
- **Examples** own demo state and layout. The native showcase and browser
  preview compile the same `example.rs`.
- **Guides** live under [apps/web/content/docs](apps/web/content/docs). Keep
  handwritten pages outside the generated `components/` and `primitives/` folders.

## Add a component

Create a folder in `crates/registry/src/components/`. Use a valid snake_case
Rust module name unique across components and primitives. The name `index` is
reserved. The folder name determines the module, docs route and JSON filename.

Use [Button](crates/registry/src/components/button/button.rs) as the Rust
template for interactive controls and [Badge](crates/registry/src/components/badge/badge.rs)
for status labels with optional links. Keep the three files together.

| File | What to write |
| --- | --- |
| `<name>.rs` | Define typed variants and defaults, then a public struct with private fields. Put required inputs in `new`, optional settings in chainable methods and styling in `RenderOnce`. |
| `example.rs` | Expose a public `View: Default + Render`. Keep demo state here. Show variants together in one responsive preview. |
| `registry.json` | Set `title`, `description` and `registryDependencies`. Add `usage` as a list of short Rust snippets and `api` as a map of method names to descriptions and defaults. |

See the [Button metadata](crates/registry/src/components/button/registry.json)
and [example](crates/registry/src/components/button/example.rs). The docs
generator places the CLI and Manual tabs above Usage, folds the full example
and builds the API table. The Rust build script discovers new modules.

For clickable controls, give each instance a stable ID, accessible name and
role. Use one GPUI `.on_click(...)` for pointer and focused Enter/Space
activation. Keep disabled controls out of the focus order and omit their
handlers. Use `cx.listener` and `cx.notify()` in the owning view for visible
state changes.

### Declare dependencies

Use `registryDependencies` for other source files, such as `"theme"` or
`"motion"`. Use `dependencies` for extra crates the installed component
imports. GPUI 0.3 is included automatically. For example, [Calendar](crates/registry/src/components/calendar/registry.json)
includes `"dependencies": { "chrono": "0.4.46" }`. Add the same crate to
[the registry manifest](crates/registry/Cargo.toml) as an optional dependency
enabled by `preview`. Check both the generated Manual command and the
manifest produced by the CLI.

### Document a variation

For a guide with several examples, add an ordered `demos` array to the
[component metadata](crates/registry/src/components/button/registry.json).
Each entry has an `id`, a short `title` and a `description` that explains
when to use it. Write one Rust expression in `demos/<id>.rs`, as in
[Outline](crates/registry/src/components/button/demos/outline.rs). Every
`id` in `registry.json` needs a matching file; `pnpm dev` and
`pnpm registry:check` fail with `ENOENT` when one is missing. The
preview supplies the component module imports, GPUI prelude, `window` and
`cx`. Include any other imports in the expression or in the Usage section.

For content that expands, set `previewHeight` in pixels on the component or
a demo. See [Accordion](crates/registry/src/components/accordion/registry.json)
for an example. Check the fully expanded layout at narrow widths.

The same Rust file powers the preview and the code beneath it. Every preview
includes a **View Code** button. The CLI
only installs component sources and dependencies. Try a single example
natively with `cargo run -p showcase -- button/outline`.

### Verify the result

Use the existing [Badge guide](http://localhost:3000/docs/components/badge)
and [registry JSON](http://localhost:3000/r/badge.json) as a reference.
Substitute your component name in these commands.

```sh
cargo run -p showcase -- badge
```

Both installation tabs are generated from registry metadata. To test the
CLI against your local changes, run these commands from the repository root.
Choose an unused directory for the temporary starter.

**Windows PowerShell**

```powershell
cargo build -p gpui-ui --locked
$cli = (Resolve-Path .\target\debug\gpui-ui.exe).Path
& $cli new badge-demo
Push-Location badge-demo
try {
    & $cli add badge
    cargo check
} finally {
    Pop-Location
}
```

**macOS and Linux**

```sh
cargo build -p gpui-ui --locked
./target/debug/gpui-ui new badge-demo
(cd badge-demo && ../target/debug/gpui-ui add badge && cargo check)
```

These paths assume Cargo's default target directory. If you set
`CARGO_TARGET_DIR`, use its `debug` directory instead.

Check the Manual tab against the installed module paths and shared source files.
Keep the temporary starter out of commits.

Rerun the Cargo command after Rust edits to see them in the native window.
For interactive components, check pointer, keyboard and visible focus behavior.

## Reuse or add a primitive

Extract a primitive when multiple components share behavior beyond GPUI's
built-in methods. List direct dependencies by folder name. The generator
resolves indirect dependencies and includes each source file once.

A new primitive needs `crates/registry/src/primitives/<name>/<name>.rs` and a
sibling `registry.json`. It gets a guide and JSON entry. Demonstrate its
behavior in a component example.

## Test theme changes

Read `Theme::current(cx).palette()` during rendering for surfaces and text
that respond to the theme. Import `crate::primitives::theme::Theme` and list
`"theme"` in `registryDependencies` when the component uses it. The
[theme toggle example](crates/registry/src/components/theme_toggle/example.rs)
shows the complete setup.

The [Theming guide](crates/registry/src/components/theme_toggle/guide.mdx) is published at `/docs/theming`. The desktop toggle uses [Switch](crates/registry/src/components/switch/switch.rs).

Check the preview in light and dark mode using the sidebar switch. Stateful
controls should keep their state. For changes to the theme itself, also
toggle from inside the preview and run `cargo run -p showcase -- theme_toggle`
to check the independent native behavior.

## Check your changes

Run the checks relevant to your change from the repository root.

| Command | What it checks |
| --- | --- |
| `pnpm registry:check` | Names, metadata, required files, missing dependencies and cycles |
| `pnpm registry:build` | Regenerates MDX and JSON only, useful for inspecting output |
| `cargo check --workspace --locked` | Compiles the native workspace, including preview modules |
| `cargo check -p previews --target wasm32-unknown-unknown --locked` | Browser-specific Rust code after the WASM target is installed |
| `pnpm test` | Registry and asset tests, all Rust workspace tests and web type checking |
| `pnpm build` | Builds optimized WASM and exports the full site after you stop the dev server |

Review `git status --short` before submitting. Keep generated files under
`apps/web/content/docs/{components,primitives}`, `apps/web/public/{r,previews}`,
`apps/web/out` and `target` out of commits. Include the affected docs route
and the browser and native checks you ran in your pull request.

## Troubleshooting

See [setup troubleshooting](README.md#troubleshooting) for MSVC, Rust, Trunk and WASM issues.
When reporting a failure, include the operating system, architecture, first
failing command and first error. Include the output of `rustc -vV`,
`rustup show active-toolchain`, `node --version` and `pnpm --version`
when relevant. Remove private paths and credentials from logs.

- **`pnpm dev` fails with `ENOENT` on a `demos/<id>.rs` path.** Each demo
  `id` in a component's `registry.json` requires a matching Rust expression
  file. Add the file or remove the `registry.json` entry.
- **`cargo check -p gpui-ui-registry` warns about an unused dependency.**
  Component sources only compile under the `preview` feature, so crate-level
  dependencies they use (for example `chrono`) must be optional and listed
  in `preview = ["dep:..."]`. Check with `cargo check --workspace --locked`,
  which enables `preview` through the showcase apps.
- **The preview still shows the previous version.** Check the dev terminal
  for the first registry or Cargo error. Fix it and save again. Restart
  `pnpm dev` after changing the generator scripts themselves.
- **The WASM target is missing.** Run `rustup target add wasm32-unknown-unknown`
  with the workspace's stable toolchain, then restart `pnpm dev`.
- **Docs pages fail with `Cannot find module 'fumadocs-mdx/webpack/mdx'`.**
  Turbopack detects the repository root (via `pnpm-lock.yaml`) as its project
  root and resolves MDX webpack loaders from there. The root
  `devDependencies.fumadocs-mdx` entry exists so pnpm links the package into
  the root `node_modules`; keep it and re-run `pnpm install` if it disappears.
- **Docs compile but native Cargo fails on macOS.** Compare `rustc --version`
  with `rustup run stable rustc --version`. If an older Homebrew compiler
  shadows Homebrew rustup, run the following in the native terminal.

  ```sh
  export PATH="$(brew --prefix rustup)/bin:$HOME/.cargo/bin:$PATH"
  cargo check --workspace --locked
  ```

## AI components

Use `crates/registry/src/components/ai_<name>/` and set `"section": "ai"` in the component’s `registry.json`. Add the short name to [AI navigation](apps/web/content/docs/ai/meta.json). For example, `ai_chat` installs with `gpui-ui add ai_chat` and publishes at `/docs/ai/chat`. Keep the preview usable without credentials or a live model. The generator owns the individual guides. Edit the [section introduction](apps/web/content/docs/ai/index.mdx) directly.

## Blocks and starters

Give a reusable block a `block_` prefix, set `"section": "blocks"` in its registry metadata and add its short name to [Blocks navigation](apps/web/content/docs/blocks/meta.json). The desktop templates and the live workspace preview share [one implementation](crates/registry/src/components/block_workspace/block_workspace.rs).

Run `cargo run -p gpui-ui -- new` to test the interactive picker. In a multi-window project, open a project twice, toggle a task in each window and close and reopen the detached window. Verify the counts stay in sync and the filters stay independent.

## Design reviews

Read [DESIGN.md](DESIGN.md) and run the [GPUI design checklist](.agents/skills/gpui-design/SKILL.md) on each iteration. Codex users can invoke `$gpui-design`. The checklist also works as a manual review without installing companion skills.

Test the interactive starter with `cargo run -p gpui-ui --bin gpui-ui -- new`. Set `GPUI_UI_REDUCED_MOTION=1` to disable the progress animation. Check that Esc cancels before any files are written. Set `NO_COLOR=1` for the plain picker.
