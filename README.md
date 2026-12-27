# GPUI UI

Copy Rust components into your [GPUI](https://gpui.rs/docs/) 0.3 app, or start a new desktop project. The native showcase and Fumadocs previews run the same component sources. The browser builds them as WebAssembly.

| Goal | Start here |
| --- | --- |
| Run a desktop example | [Platform setup](#platform-setup), then [native showcase](#native-showcase) |
| Work on the docs or browser previews | [Local documentation](#local-documentation) |
| Create an app or add components | [CLI and manual installation](#install-components) |
| Contribute a component | [Contributing](CONTRIBUTING.md) and [GPUI component guide](crates/registry/GPUI_CONTEXT.md) |

## Platform setup

Install Git and stable Rust through [rustup](https://rustup.rs/). Run commands from the repository root unless a step changes directory. Rust-only development does not require Node.js, pnpm or Trunk.

```sh
git clone https://github.com/wizaye/ui.git
cd ui
rustup toolchain install stable
rustup show active-toolchain
rustc -vV
cargo --version
```

### Windows

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) with **Desktop development with C++**, the MSVC tools matching your architecture and a Windows 10 or 11 SDK. Open **Developer PowerShell for Visual Studio** after installation. A WASM build also compiles host tools, so it needs a working native linker.

```powershell
where.exe rustup
where.exe cargo
where.exe link.exe
rustc -vV
rustup which rustc
```

The Rust host should end in `-pc-windows-msvc`. The first linker should be the one installed by Visual Studio. If Git or MSYS appears first, use the matching Developer PowerShell. For x64 with a GNU Rust host, select the MSVC toolchain in this checkout with `rustup override set stable-x86_64-pc-windows-msvc`. On ARM64 use `stable-aarch64-pc-windows-msvc`.

For native graphics and SDK requirements, see [GPUI on Windows](https://gpui.rs/docs/platforms/windows/). If the native release build reports a missing `fxc.exe`, check the installed Windows SDK components.

### macOS

Install Xcode and complete its first launch. If the compiler reports missing Metal tools, check the selected developer directory with `xcode-select -p` and follow [GPUI on macOS](https://gpui.rs/docs/platforms/macos/). This workspace enables runtime shaders and font rendering.

If Homebrew's standalone Rust precedes rustup, compare `rustc --version` with `rustup run stable rustc --version`. With Homebrew rustup, use the following in the current shell.

```sh
export PATH="$(brew --prefix rustup)/bin:$HOME/.cargo/bin:$PATH"
```

### Linux and FreeBSD

Install the native toolchain, display libraries and graphics driver for your desktop. On Debian or Ubuntu run

```sh
sudo apt update
sudo apt install build-essential pkg-config libfontconfig-dev libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1 libssl-dev
```

The native showcase needs a graphical session with Wayland or X11. See [GPUI's platform guide](https://gpui.rs/docs/platforms/linux/) for other distributions and FreeBSD.

## Native showcase

```sh
cargo check --workspace --locked
cargo run -p showcase -- accordion
```

Try `accordion/multiple`, `badge/variants`, `badge/rtl`, `button`, `calendar`, `checkbox`, `progress`, `switch` or `theme_toggle` in place of `accordion`. The main Accordion example starts with one panel open. Switch headings to see the chevrons change direction and the panels slide to their new heights.

## Local documentation

Install [Node.js](https://nodejs.org/) 22.13 or newer and [pnpm](https://pnpm.io/installation) 10.18.1. If pnpm is missing, install it with `npm install -g pnpm@10.18.1`. On Windows, use `npm.cmd` and `pnpm.cmd` if PowerShell blocks the script wrappers.

```sh
node --version
pnpm --version
pnpm install --frozen-lockfile
pnpm run setup
pnpm dev
```

`pnpm run setup` checks the Rust host, installs missing preview tools, then checks the desktop workspace and WASM target. It runs without opening a desktop window.

Open the [Introduction](http://localhost:3000/docs) or use the port printed by Next.js. The first run installs the WASM target if needed, looks for Trunk, builds the preview, generates the registry and starts Next.js. Allow time for the first Rust build.

The script uses an existing Trunk executable or downloads [Trunk 0.22.3](https://github.com/trunk-rs/trunk/releases/tag/v0.22.3) into `target/tools/bin`, checks its SHA-256 and falls back to a Cargo install when necessary. The first build needs network access for dependencies and Trunk's WASM tools. A browser with WebGPU or WebGL2 is required for previews.

### Troubleshooting

| Symptom | Check |
| --- | --- |
| Windows cannot find Rust or reports `ENOENT` | Reopen Developer PowerShell. Check `where.exe rustup`, `where.exe rustc` and `where.exe cargo`. A standard rustup installation places the proxies in `$HOME\.cargo\bin`. |
| Missing `link.exe` or `LNK1104` for a Windows SDK library | Verify the C++ workload and Windows SDK in Visual Studio Installer, then reopen Developer PowerShell. |
| Missing `core` or `std` for WASM | Run `rustup target add wasm32-unknown-unknown --toolchain stable` followed by `pnpm run setup`. |
| Trunk download or extraction fails | Check GitHub release access and `tar`. Alternatively install with `cargo install --locked --version 0.22.3 trunk`, then verify `trunk --version`. |
| Need to check metadata without building WASM | Run `pnpm registry:check`. Use `pnpm registry:build` to regenerate the JSON and MDX only. |
| Preview is stale | Check the first terminal error. After pulling changes, restart any server started with an older generator. Stop it before a production build. |

## Install components

Run `gpui-ui new` for the interactive template picker, or use `gpui-ui new studio --template multi-window` and run `cargo run` inside `studio`. The [app templates](apps/web/content/docs/templates.mdx) include single-window and multi-window dashboards with local sample data. Browse the [block gallery](http://localhost:3000/blocks) during local development. Install blocks independently with `gpui-ui add block_login block_sidebar`.

Run `cargo gpui-ui new` after installation, or `cargo run -p gpui-ui -- new` from this repository. Enter a project name and select a starter with the arrow keys. On templates with optional features, press Space to toggle each feature and Enter to continue. The CLI prints the commands to run your project.

Choose **tui** for a standalone Ratatui task board, or run `gpui-ui new console --template tui`. Inside the new project, run `cargo run`, move with the arrow keys, toggle tasks with Space and exit with Q. Set `NO_COLOR=1` for plain prompts.

Use `gpui-ui list` to browse controls and [AI components](apps/web/content/docs/ai/index.mdx) separately. For example, `gpui-ui add ai_chat` installs a conversation view with simulated replies. Use `gpui-ui add message` for the base layout or `gpui-ui add ai_message` for the interactive reply example.

From this checkout, install the CLI once. Reinstall after registry updates because the CLI bundles the source at build time.

```sh
cargo install --locked --path crates/cli
gpui-ui list
```

### Scaffold a saved dashboard

The install command provides both `gpui-ui` and `cargo gpui-ui`. Open the [composer](http://localhost:3000/create) with `pnpm dev`, choose a style and optional components, then select **Get Code** and **Copy Command**. Run the command in a parent directory outside this repo.

```sh
cargo gpui-ui init studio --preset "<saved composer URL>" --template dashboard
cd studio
cargo run
```

The CLI checks the downloaded settings against the 24-character preset ID and writes the app, selected fonts, dependencies and theme together. For a bare ID, set `GPUI_UI_URL` to the server origin (default `http://localhost:3000`). Use HTTPS for remote servers. To scaffold with defaults offline, use `cargo gpui-ui init studio`.

Studio groups 14 bundled font families under **Sans** and **Mono**. Selecting a family loads it on demand for the preview. The CLI copies the selected font and its license into the app’s `fonts/` directory. The preset server, preview and CLI share [one font catalog](crates/registry/fonts/catalog.json).

**Get Code** also supports existing projects with `cargo gpui-ui apply --preset "<saved composer URL>"`. After the first application, use `--only theme` or `--only fonts` for selective updates. The **Theme** tab exports Rust tokens.

### Standalone components

For a new desktop app, run these commands from a parent directory of your choice. The destination must be new.

```sh
gpui-ui new my-app --template counter
cd my-app
gpui-ui add accordion calendar
cargo run
```

The counter template already includes Button. For an existing Cargo package, run `gpui-ui add button accordion` beside its `Cargo.toml`. Add the new controls to your view to display them. The CLI registers modules, adds missing dependencies and preserves shared files. It refuses to overwrite explicitly requested source files.

### SVG icons

Generate typed GPUI elements from the package root. The CLI installs the Icon wrapper and writes editable Rust functions with inline vector data. No icon-pack crate or loose SVG files are needed at runtime.

```sh
gpui-ui icons add lucide:rocket phosphor:planet:bold thesvg:google
gpui-ui icons add ./art/mark.svg
```

Import `crate::components::icon::{lucide, phosphor, thesvg, custom}` and use `lucide::rocket().size(px(20.0))`, `phosphor::planet_bold()`, `thesvg::google()` or `custom::mark()`. See the [Icon guide](http://localhost:3000/docs/components/icon).

### Appearance

The [Theming guide](http://localhost:3000/docs/theming) covers the shared palette and the standalone desktop switch. Run `gpui-ui add theme_toggle` to include Switch and its dependencies. If you replace an older toggle by hand, add `switch` first. When updating a previously installed Progress, merge the new `transition` helper from the [motion primitive](crates/registry/src/primitives/motion/motion.rs) into your local copy.

For custom module layouts, open **Manual** in the component guide. When updating older copies of Accordion, Button or Theme Toggle, also add the [motion primitive](crates/registry/src/primitives/motion/motion.rs) with `gpui-ui add motion` if missing. Calendar uses `chrono`.

## Build and test

| Command | Result |
| --- | --- |
| `pnpm test` | Registry and asset tests, Rust workspace tests and web type checking |
| `pnpm build` | Optimized preview, registry and static site under `apps/web/out` |
| `pnpm --filter web start` | Serve the exported site locally |

See [web development and deployment](apps/web/README.md) for asset caching and theme synchronization.
