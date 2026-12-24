# GPUI UI

Rust components for [GPUI](https://gpui.rs) 0.3. Try them in the docs, read
the source, copy it into your app. The browser preview runs the same Rust
compiled to WASM.

## Development setup

### Prerequisites

- **Node.js 22+** and **pnpm 10** — `corepack enable` picks up the pinned version.
- **Rust stable via [rustup](https://rustup.rs)** — not Homebrew's `rustc`
  alone. The dev script needs `rustup` on PATH to add the WASM target and to
  keep a Homebrew compiler from shadowing the toolchain.
- **Trunk** — optional. `pnpm dev` downloads a prebuilt binary automatically;
  installing it yourself (`brew install trunk`) just skips that ~8 MB download.

### First-time setup

```sh
git clone https://github.com/wizaye/ui.git
cd ui
pnpm install --frozen-lockfile
pnpm dev
```

The first `pnpm dev` does four things before the site is usable:

1. Adds the `wasm32-unknown-unknown` Rust target if it's missing.
2. Downloads the Trunk binary for your platform (falls back to compiling it
   only on unsupported platforms).
3. Compiles the WASM preview — the slow part, several minutes on a cold cache.
4. Starts the docs site at <http://localhost:3000>.

Everything is cached under `target/`, so later runs go straight to the fast
path. If port 3000 is taken, Next.js prints the alternate port — use that one.

### Everyday commands

| Command | What it does |
| --- | --- |
| `pnpm dev` | Docs site + live WASM preview, rebuilds on save |
| `pnpm test` | Registry checks, Rust tests, web typecheck |
| `cargo check --workspace --locked` | Compile the native workspace |
| `cargo run -p showcase -- button` | Open a component in a native window |
| `pnpm build` | Production build into `apps/web/out` |

### Troubleshooting

- **Stuck on "Downloading Trunk"** — it's fetching ~8 MB from GitHub; on a
  slow or restricted network it can take a bit. Installing Trunk yourself
  (`brew install trunk`) skips the download entirely.
- **Homebrew rustc shadows rustup** — if native builds pick the wrong
  compiler:

  ```sh
  export PATH="$(brew --prefix rustup)/bin:$HOME/.cargo/bin:$PATH"
  ```

- **"wasm32-unknown-unknown target is not installed"** — Rust is present but
  not managed by rustup, or rustup isn't on PATH. Install Rust from
  <https://rustup.rs>, then run `rustup target add wasm32-unknown-unknown`.
- **Preview is blank or stale** — check the `pnpm dev` terminal for the first
  Cargo or Trunk error; Rust edits rebuild automatically after a short delay.

## Add components to your app

Each component guide has **CLI** and **Manual** install tabs.

```sh
cargo install --locked --path crates/cli   # once
gpui-ui add button badge theme_toggle      # in your app's directory
cargo check
```

The CLI installs shared primitives once, adds GPUI 0.3 if missing, and never
overwrites existing files. Reinstall it to pick up registry changes.

## Make a change

Keep `pnpm dev` running; Rust edits rebuild the preview automatically.

| To change | Edit |
| --- | --- |
| Component behavior or styling | `crates/registry/src/components/<name>/<name>.rs` |
| Shared palette | `crates/registry/src/primitives/theme/theme.rs` |
| Preview demo state | `crates/registry/src/components/<name>/example.rs` |
| Docs metadata | `crates/registry/src/components/<name>/registry.json` |

See the [component guide](crates/registry/GPUI_CONTEXT.md) for state,
accessibility and theming conventions, and [Contributing](CONTRIBUTING.md)
for checks and troubleshooting.

```sh
cargo run -p showcase -- button   # native window, second terminal
```

## Light and dark mode

`theme_toggle("appearance", cx)` renders a switch backed by the platform
appearance. Read `Theme::current(cx).palette()` while rendering to pick up
surface and text colors.

## Build for production

```sh
pnpm build          # exports site + WASM to apps/web/out
pnpm --filter web start
```

Serve `apps/web/out` at your domain. Set `SITE_URL` before building for
absolute social image URLs. The `out/_headers` file sets long-lived caching
for hashed preview assets — apply equivalent rules on hosts that ignore it.
