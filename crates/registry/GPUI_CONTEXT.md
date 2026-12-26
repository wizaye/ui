# GPUI context for component authors

This guide applies the [official GPUI book](https://gpui.rs/docs/) to the copyable Rust sources in this registry. Use [Contributing](../../CONTRIBUTING.md) for file creation, metadata and local development commands.

**Compatibility baseline** — The [workspace](../../Cargo.toml) requests GPUI 0.3 and the [lockfile](../../Cargo.lock) resolves both [gpui](https://docs.rs/gpui/0.3.0/gpui/) and [gpui_platform](https://docs.rs/gpui_platform/0.3.0/gpui_platform/) to 0.3.0. The online book tracks development. Check the locked API before adopting an example, especially in tests.

## Trace a button click

1. The [counter starter](templates/counter.rs) owns the count. During each render it builds a button with a stable ID, a variant label and a listener bound to the view.
2. [Button](src/components/button/button.rs) owns the GPUI `div`, accessible name, focus and activation. Its `RenderOnce` applies size and variant styles, then attaches interaction handlers only when enabled.
3. When the user activates the control, `cx.listener` gives the callback mutable access to the view. It increments the count and calls `cx.notify()`. GPUI rebuilds the affected UI on a subsequent frame. The example updates the count below the controls. The [counter demo](src/components/button/demos/counter.rs) changes the label while keeping its ID stable.

Use that division of responsibility for new controls. For example, a checkbox can accept an ID, label, checked value and change callback. The parent owns the value, the control draws the mark and exposes the checked state, and GPUI handles activation. A form reset can then change the value without synchronizing two copies.

## Choose the layer

| Need | Implementation here |
| --- | --- |
| Shared interaction or theme behavior | Put the reusable part in `src/primitives`. Return a builder such as `Stateful<Div>` when callers need to refine it. |
| Styled, copyable UI | Use a function returning `impl IntoElement`. For deferred rendering with access to the current app, derive `IntoElement` and implement `RenderOnce`. |
| Persistent view with its own lifecycle | Implement `Render`, create an entity with `cx.new` and retain its handle. Examples expose a public `View: Default + Render` for the [window launcher](src/lib.rs). |
| Custom geometry, text selection or painting | Start with built-in elements. Implement `Element` when you need control of layout, prepaint and paint. Include hit testing and accessibility in the design. |
| Window, platform, browser or docs behavior | Keep it in the relevant host. Installed components should work with the consumer's own application startup. |

Use `crate::primitives::…` imports and list each direct registry dependency in [registry.json](src/components/button/registry.json). Check that copied files work with the [starter manifest](templates/Cargo.toml.in). A crate available to the preview host may be missing in a consumer project.

[build.rs](build.rs) discovers the sources. The `preview` feature compiles the examples and the `starter` feature embeds source for the CLI. The [docs publisher](../../scripts/registry.mjs) reads the same files. Change the Rust source once and let each path consume it.

See [Overview](https://gpui.rs/docs/concepts/overview/) and [Views and Elements](https://gpui.rs/docs/concepts/views-elements/). In the [example gallery](https://gpui.rs/docs/examples/), study `uniform_list` for long, equal-height lists, `data_table` for virtualized rows, `popover` for overlays and `input` for text editing.

## State, ownership and redraws

| State lifetime | Where to keep it |
| --- | --- |
| Caller needs to read, reset or persist it | A parent view field or shared `Entity<T>`. Pass the current value and a callback into the control. |
| Temporary state tied to a rendered control | `window.use_state(cx, …)` at a stable call site. For repeated instances at one site use `window.use_keyed_state(key, cx, …)` with a stable data key. Assume state may disappear when an item leaves the rendered tree. |
| App-wide preference | A GPUI `Global`, as in [Theme](src/primitives/theme/theme.rs). Use a view field for a preference that must differ per window. |

- Accept `&App` for reads, `&mut App` for app changes and `&mut Context<Self>` for view-specific work. Pass `&mut Window` before the context when handling focus or window input. Use the inner callback's context during updates.
- Cloning an entity handle shares its state. Use `downgrade()` for back-references. Inside `update`, use the supplied value directly. Re-entering the same entity through another handle can panic.
- Call `notify()` after a visible mutation. Use `observe` to read the latest state. For a specific event payload, implement `EventEmitter<E>`, call `emit` and listen with `subscribe`. Emit and notify separately when both are needed.
- Register subscriptions during initialization. Store the handle so replacing or dropping it disconnects the listener. Detach only when the listener should last for the full shared lifetime. Registering on every render can multiply callbacks.

See [Entities and Data Flow](https://gpui.rs/docs/concepts/entities/) and [Contexts](https://gpui.rs/docs/concepts/contexts/).

## Input and accessibility

- Keep the path of ancestor IDs plus the control's ID unique and stable. Use a record ID for reorderable rows. Changing a label, count or theme should preserve identity.
- For ordinary activation, use GPUI’s `.id(...).focusable().tab_stop(true).on_click(...)` directly. A focused clickable element already handles Enter and Space. Adding another handler for the same keys can fire a callback twice. Provide visible keyboard focus in both palettes.
- **Tab traversal needs host wiring.** `.tab_stop(true)` marks a destination. A host must bind Tab and Shift-Tab to call `window.focus_next(cx)` and `window.focus_prev(cx)`. The native showcase handles both keys. The web preview leaves Tab traversal to the browser. Test focus traversal separately from clicking a control and pressing Space.
- For programmatic focus, create a `FocusHandle` once, retain it and use `.track_focus(&handle)`. For menus and popovers, decide where focus moves on opening and where it returns on dismissal.
- For shortcuts, define named actions, register bindings once in the host and set a matching `.key_context(...)` on the focus path. Handle with `.on_action(...)`. Capture travels toward focus and continues by default. Bubbling travels back toward the root and stops at a handler unless it calls `cx.propagate()`.
- Give each control a meaningful role and accessible name. The [Switch](src/components/switch/switch.rs) used by the theme toggle sets `Role::Switch` and exposes its value through `.aria_toggled(...)`. Keep names stable for switches. Route additional assistive actions through `.on_a11y_action(...)` to the same state updates as pointer input.
- Verify name, state, activation and focus with a native screen reader. Check contrast and larger text. A browser preview alone cannot verify native AccessKit behavior.

See [Focus](https://gpui.rs/docs/concepts/focus/), [Actions and Key Bindings](https://gpui.rs/docs/concepts/actions/) and [Accessibility](https://gpui.rs/docs/app/accessibility/).

## Motion

Use [progress](src/primitives/motion/motion.rs) during rendering for a reversible
transition. Supply a stable ID, target boolean, duration in milliseconds,
window and app. For repeated controls, scope the ID with
`window.with_element_namespace`. The helper samples GPUI’s clock, starts
at the initial target and requests frames only while moving.

[Accordion](src/components/accordion/accordion.rs) measures the unsqueezed
child during prepaint, clips the parent to a fraction of its height and
uses that fraction for chevron rotation. Keep the panel mounted until its
collapse finishes. Check rapid reversals, a wrapped label, an initially
open item and resizing. [Theme Toggle](src/components/theme_toggle/theme_toggle.rs)
updates the global immediately and animates only the knob.

## Theme, rendering and latency

Read `Theme::current(cx).palette()` while rendering. Until the app sets a preference, the theme follows the platform appearance. `Theme::set` updates the global, requests the platform appearance and refreshes windows when the stored preference changes. Use local notification for a local change such as a counter increment.

The [native showcase](../../apps/showcase/src/main.rs) starts the platform application. The [WASM host](../../apps/previews/src/main.rs) initializes GPUI, registers Geist and starts the selected example. Both use the same Rust view.

The [preview bridge](../../apps/previews/src/theme_sync.rs) receives the docs theme from the parent, verifies origin and sender, and suppresses echoes. A local toggle updates GPUI immediately and signals the same-origin frame element in the same input turn. Preserve that path. Waiting for a parent round trip before painting can introduce lag. Treat `gpui:ready` as bridge readiness and `gpui:painted` as the first-frame signal.

For slow interactions, distinguish first-load WASM and font costs from work repeated on every render. Keep I/O, expensive parsing and task creation out of the render loop. For native background work, pass owned inputs to `cx.background_spawn`, await from `cx.spawn`, then update through the weak entity and notify. Use `spawn_in` when the result needs a window. Handle a closed window, a dropped entity or a stale result. Store a task to cancel it on replacement, await it for its result or deliberately detach it. Cancellation takes effect at a yield point.

The preview uses stable Rust and `single_threaded_web()`. A foreground future can still block input, and this build cannot assume a worker thread. Bound computation per frame and measure in the browser. The upstream multithreaded gallery has different toolchain and cross-origin isolation requirements.

See [Async and Background Work](https://gpui.rs/docs/concepts/async/) and [Web](https://gpui.rs/docs/platforms/web/).

## Verify a change

Run from the repository root. Replace `button` with the component's registry name.

```sh
pnpm registry:check
cargo check --workspace --locked
cargo check -p previews --target wasm32-unknown-unknown --locked
cargo test --workspace --locked
cargo run -p showcase -- button
```

Use `pnpm dev` to compare the same example in Fumadocs. Exercise two instances together, change their order, activate each once, and switch themes in both directions. Check that the correct state changes once, focus stays predictable and theming preserves local state. For a new dependency, try the manual and CLI installation paths in a clean consumer.

For pure logic, use ordinary Rust tests. For simulated interactions, GPUI's [testing guide](https://gpui.rs/docs/concepts/testing/) uses a matching `gpui` dev-dependency with `test-support` and `#[gpui::test]`. The registry currently has no such dev-dependency. Use `TestAppContext` for entities and a visual test context for hit testing and action routing. Drive ready tasks with `run_until_parked()` and use the test clock for delays.

### Differences verified against 0.3.0

| Upstream development docs | What to use here |
| --- | --- |
| Owned visual contexts and explicit test frame helpers | `add_window_view` returns an entity and `&mut VisualTestContext`. The newer `run_frame` and `run_until_parked_with_frame` helpers are absent. |
| Simulated keystrokes include release events | In 0.3.0 supply the key-up event explicitly for release-driven activation tests. |
| `.aria_disabled(...)` | This builder is absent. Enforce disabled behavior across all input paths and verify what assistive tools announce. |
| Executor timers return `Timer` | `BackgroundExecutor::timer` returns `Task<()>` here. Awaiting the delay works in both versions. |

On upgrade, compare [versioning](https://gpui.rs/docs/reference/versioning/), [release notes](https://gpui.rs/docs/reference/release-notes/) and [migration steps](https://gpui.rs/docs/reference/migrations/). Check the workspace and starter together. Run `cargo tree -d` if identically named GPUI types fail to match. Recheck this table against the new lockfile.

## Platform troubleshooting

Start with the [introduction](https://gpui.rs/docs/), [installation instructions](https://gpui.rs/docs/installation/) and [troubleshooting guide](https://gpui.rs/docs/troubleshooting/). A minimal upstream example helps separate a backend problem from a component bug.

| Platform | First checks |
| --- | --- |
| [macOS](https://gpui.rs/docs/platforms/macos/) | For invisible glyphs check `font-kit`. For Metal tool errors check the selected Xcode installation. This workspace enables `runtime_shaders`. |
| [Windows](https://gpui.rs/docs/platforms/windows/) | Check the Rust MSVC toolchain, C++ build tools and Windows SDK. Test the oldest supported runtime separately. |
| [Linux and FreeBSD](https://gpui.rs/docs/platforms/linux/) | Check Wayland or X11 features, development libraries, GPU driver and access to the running desktop session. |
| [Web](https://gpui.rs/docs/platforms/web/) | Check the WASM target, Trunk, WebGPU or WebGL2 support and font registration. For a blank embedded preview compare the standalone preview with the iframe handshake. |

For framework defects, follow [Contributing to GPUI](https://gpui.rs/docs/contributing/) with a minimal reproduction, locked versions, platform, expected behavior and observed result. The [GPUI community](https://gpui.rs/community/) is a place to discuss upstream patterns.
