# daisyUI components for Dioxus

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/dioxus-daisyui-components/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/dioxus-daisyui-components/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/dioxus-daisyui-components/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/dioxus-daisyui-components)

**Build Dioxus web apps with [daisyUI](https://daisyui.com) components you can edit in your own source tree.**

Use `dx components add` to copy only the components you need from the Git registry.
Your app supplies Tailwind CSS and daisyUI. The registry ships no stylesheet or theme,
so changing `data-theme` restyles the components along with the rest of your app.

[Live demo](https://daisyui-components.dioxus.cc) · [Examples](https://daisyui-components.dioxus.cc/components) · [Documentation](#documentation)

[![Button previews showing daisyUI color variants and sizes from XS to XL](docs/images/preview.png)](https://daisyui-components.dioxus.cc/components/button)

## Features

- 🎨 **Typed styling** — Combine color and size props with your own Tailwind classes.
- ⌨️ **Keyboard interaction** — Use dialogs and menus with focus management from [`dioxus-primitives`](https://github.com/DioxusLabs/components).
- 📝 **Native controls** — Keep browser editing, validation and form submission for inputs and textareas.
- 🧩 **Composable forms** — Connect controls to labels, descriptions and errors, or render a form from a schema.

## Quick start

Start in a Dioxus 0.7 app with the `web` feature enabled on `dioxus`. You'll need the
[Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started/) (`dx` 0.7.10), the
`wasm32-unknown-unknown` Rust target and npm. From the directory containing `Cargo.toml`,
install daisyUI and the button:

```bash
npm install 'daisyui@^5.8.3'
dx components add button --git https://github.com/sagikazarmark/dioxus-daisyui-components.git \
  --rev 2ac56edda4237cc868974cffc7a72e6caae3dddf
```

`dx` copies the button into `src/components/` and adds its Cargo dependencies.
`--rev` selects this example's revision even if `dx` has cached an older registry.
For a local checkout next to your app, use `dx components add button --path ../dioxus-daisyui-components` instead.

Create `tailwind.css` next to `Cargo.toml` (or add the plugin to your existing Tailwind 4 input):

```css
@import "tailwindcss";
@plugin "daisyui";
```

`dx serve` and `dx build` scan your app's source and generate `assets/tailwind.css`.
In `src/main.rs`, declare the new module and load the generated stylesheet:

```rust
mod components;

use components::button::{Button, ButtonColor, ButtonSize};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut clicks = use_signal(|| 0_u32);

    rsx! {
        document::Stylesheet { href: asset!("/assets/tailwind.css") }
        Button {
            color: ButtonColor::Primary,
            size: ButtonSize::Lg,
            class: "w-full",
            id: "counter",
            onclick: move |_| clicks += 1,
            "Clicks: {clicks}"
        }
    }
}
```

Run the app:

```bash
dx serve --platform web
```

Open the address printed by `dx`. You should see a large, full-width button in the
theme's primary color. Clicking it changes **Clicks: 0** to **Clicks: 1**.
Your classes append to the button's classes; other attributes override its defaults.

### Use the library through Cargo

To share all components without copying them into `src/`, skip `dx components add`.
The library is unpublished on crates.io. With this repository checked out next to
your app, add the following dependency to the app's `Cargo.toml`:

```toml
[dependencies]
dioxus-daisyui-components = { path = "../dioxus-daisyui-components" }
```

In the example above, replace `mod components;` with
`use dioxus_daisyui_components::components;`. No library features are required.
`demo`, `web` and `desktop` on this package are for the demo binary.

Tailwind does not automatically scan dependencies outside your app. Keep the same
daisyUI setup and add `@source` to `tailwind.css` so the build includes the utilities
used by components such as [`Field`](src/components/field/README.md):

```css
@import "tailwindcss";
@source "../dioxus-daisyui-components/src/components";
@plugin "daisyui";
```

Resolve `@source` relative to `tailwind.css`. If you use a Git submodule or `cargo vendor`,
point it at the matching `src/components` directory. Cargo's hashed Git cache paths
vary across machines, and a manual safelist can fall behind when utilities change.
Structural styles such as the [switch's hidden form control](src/components/switch/README.md)
work independently of Tailwind discovery.

## Examples

Try the [button in dark mode](https://daisyui-components.dioxus.cc/components/button?theme=dark)
and open **Code** to see the Rust source that renders each example. The theme switcher
updates `?theme=` in the URL so you can share a particular view. Missing or unknown
themes fall back to `light`.

| Example | What to try | Demo |
|---|---|---|
| [Button](src/components/button/docs/examples/interactive.rs) | Compare active and disabled buttons with the same click handler. | [Try Button](https://daisyui-components.dioxus.cc/components/button) |
| [Dialog](src/components/dialog/docs/examples/overview.rs) | Open a dialog, move focus and dismiss it with Escape. | [Try Dialog](https://daisyui-components.dioxus.cc/components/dialog) |
| [Schemaform](src/components/schemaform_daisyui/docs/examples/overview.rs) | Clear the display name and submit to see validation messages. | [Try Schemaform](https://daisyui-components.dioxus.cc/components/schemaform_daisyui) |

To run the [demo](src/demo/main.rs) locally, run `devenv up demo:serve` from this repository.
The [development shell](devenv.nix) supplies a WASM-capable `clang` for syntax highlighting
and starts the stylesheet watcher. The server uses the first available port from 8080.
For a native window, follow the [desktop prerequisites and run instructions](docs/desktop-smoke.md#run-it).

## Documentation

| I want to… | Start here |
|---|---|
| Find a component and try its props | [Interactive catalog](https://daisyui-components.dioxus.cc/components) |
| Understand how state maps to daisyUI selectors and which classes are omitted | [Component READMEs](src/components/), for example [Dialog](src/components/dialog/README.md) |
| Compare the registry with upstream daisyUI | [Coverage and differences](docs/daisyui-coverage.md) |
| Use the whole library instead of copying components | [Cargo dependency and CSS setup](#use-the-library-through-cargo) |

## Platform support

| Platform | Support | Notes |
|---|---|---|
| Web (client-side WASM) | Supported | Playwright interaction and axe accessibility checks cover Chromium, Firefox and WebKit. Screenshot comparisons run on Chromium only. |
| Desktop (WebView) | Unverified | The demo has built natively on Linux. Interactive checks are still pending for each OS and WebView. See the [desktop smoke checklist](docs/desktop-smoke.md). |

Both renderers provide `document::eval` and `MountedData` for DOM access. A native build
or a Playwright WebKit run does not verify desktop interaction. There are no automated
desktop tests or desktop screenshot comparisons.

## Compatibility

| Dependency | Supported version |
|---|---|
| Rust | 1.92 or later, as declared in [Cargo.toml](Cargo.toml) |
| Dioxus | 0.7 |
| Tailwind CSS | 4 (`dx` 0.7.10 uses 4.1.5 by default) |
| daisyUI | 5.8.3 or later in 5.x |

Updating a component or Cargo dependency does not update your CSS. Upgrade your app's
daisyUI plugin and rebuild Tailwind to pick up pressed toggles, mixed checkboxes and
the slider's `--range-radius`. A `tailwind.config.js` or `tailwind.config.ts` file
selects Tailwind 3 in `dx` 0.7.10; use the CSS configuration above instead.

Without npm, download `daisyui.js` from a compatible [daisyUI release](https://github.com/saadeghi/daisyui/releases)
alongside `tailwind.css` and use `@plugin "./daisyui.js";`. For custom themes, also
download `daisyui-theme.js`. Track the version and update vendored files yourself.

## Related projects

| Project | Description |
|---|---|
| [`dioxus-field`](https://github.com/sagikazarmark/dioxus-field) | Supplies the bindings and accessibility metadata used by [`Field`](src/components/field/README.md) and its controls. |
| [Schemaform](https://github.com/sagikazarmark/schemaform) | Render schema-driven forms with the registry's [`schemaform_daisyui`](src/components/schemaform_daisyui/README.md) widgets and add-ons. |

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
