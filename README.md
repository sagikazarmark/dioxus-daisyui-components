# daisyUI components for Dioxus

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/dioxus-daisyui-components/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/dioxus-daisyui-components/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/dioxus-daisyui-components/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/dioxus-daisyui-components)

**Build Dioxus web apps with [daisyUI](https://daisyui.com) components you can edit in your own source tree.**

Use `dx components add` to copy only the components you need from the Git registry.
Your app supplies Tailwind CSS and daisyUI. The registry ships no stylesheet or theme,
so changing `data-theme` restyles the components along with the rest of your app.

[Live demo](https://daisyui-components.dioxus.cc) · [Examples](https://daisyui-components.dioxus.cc/components) · [Documentation](#documentation)

## Features

- 🎨 **Typed styling** — Combine color and size props with your own Tailwind classes.
- ⌨️ **Keyboard interaction** — Use dialogs and menus with focus management from [`dioxus-primitives`](https://github.com/DioxusLabs/components).
- 📝 **Native controls** — Keep browser editing, validation and form submission for inputs and textareas.
- 🧩 **Composable forms** — Connect controls to labels, descriptions and errors, or render a form from a schema.

## Setup

`dx` runs its own pinned Tailwind (v4.1.5) over a single stylesheet at your crate root, and that
file is the only input it processes. Everything below assumes that file is `tailwind.css`.

### 1. Load Tailwind and daisyUI

The minimum supported version is **daisyUI 5.8.3**. The demo pins that version, but installing
Components or updating the Cargo dependency does not update your CSS. Update your app's plugin
and rebuild Tailwind: older stylesheets can leave pressed toggles and mixed checkboxes looking
inactive, and Slider uses the new `--range-radius` property.

Install daisyUI from npm next to your crate:

```shell
npm install 'daisyui@^5.8.3'
```

And write `tailwind.css` at your crate root:

```css
@import "tailwindcss";
@plugin "daisyui";
```

<details>
<summary>Without a package manager</summary>

daisyUI ships a self-contained plugin bundle for exactly this, so a project that will not add
npm can vendor it instead. Download `daisyui.js` from [daisyUI 5.8.3 or later in 5.x][releases] into your
crate (plus `daisyui-theme.js` if you define custom themes) and point `@plugin` at it by
relative path:

```css
@import "tailwindcss";
@plugin "./daisyui.js";
```

The npm route is the recommended one: vendoring makes a daisyUI upgrade a manual download
rather than a lockfile bump, and nothing records which version you are on.

[releases]: https://github.com/saadeghi/daisyui/releases
</details>

### 2. Bundle the generated stylesheet

`dx` writes the compiled CSS next to your assets; bundle it from your app:

```rust
const TAILWIND: Asset = asset!("/assets/tailwind.css");

rsx! {
    document::Stylesheet { href: TAILWIND }
}
```

### 3. Install a component

```shell
dx components add button --path /path/to/dioxus-daisyui-components
```

The first install creates `src/components/` and prints the one manual step it leaves to you:
add `mod components;` to your `main.rs`. Cargo dependencies are added for you.

Then rebuild. `dx serve` and `dx build` run Tailwind over your stylesheet, which is where the
component's class names are picked up. There are no other setup steps.

> The registry is published as a git registry (`dx components add button --git <url>`) once the
> dialog component lands. Until then it installs by local path.

### Cargo library consumption

The root library can also be consumed through Cargo, but Tailwind does not scan Cargo dependency
checkouts automatically. The consuming application must make the dependency available at a stable,
application-controlled path (for example as a path dependency, Git submodule, or under `vendor/`
with `cargo vendor`) and add its Component source to `tailwind.css`:

```css
@import "tailwindcss";
@source "./vendor/dioxus-daisyui-components/src/components";
@plugin "daisyui";
```

The path is relative to `tailwind.css`; adjust it to the chosen stable location. Pointing Tailwind
at Cargo's generated Git checkout is not a portable contract because that path includes
Cargo-managed repository and revision hashes. A manual utility safelist is possible but not
recommended: it must be updated whenever a Component adds or changes utility-backed defaults.

daisyUI component classes and application-owned utilities still come from the consuming build, and
the Registry ships no stylesheet. Behavior-critical structural styles, such as hiding the Switch's
additional native form participant, do not rely on Tailwind discovery.

## Usage

Every daisyUI styling axis is its own prop, so they combine freely the way daisyUI's classes do:

```rust
use crate::components::button::{Button, ButtonColor, ButtonSize};

rsx! {
    Button {
        color: ButtonColor::Primary,
        size: ButtonSize::Lg,
        onclick: move |_| tracing::info!("clicked"),
        "Save"
    }
}
```

Your own classes concatenate with the component's, and your own attributes override it:

```rust
rsx! {
    Button { class: "w-full", id: "save", "Save" }
}
```

## Development

The devenv shell supplies Rust with the `wasm32-unknown-unknown` target, npm, `just`, a
wasm-capable clang, `dx` and `wasm-bindgen` at the versions `Cargo.lock` pins, and the browsers
for the Playwright release in `tests/browser/package-lock.json`. `just` lists the recipes and
`just ci` runs the CI checks. Only the local screenshot comparison needs Docker.

Start the demo with hot reload:

```shell
devenv up demo:serve
```

This builds the stylesheet before starting the `demo:assets` watcher and `demo:serve`
([`devenv.nix`](devenv.nix)). The server gets the first available port from 8080 up.
To run the [demo recipes](demo.just) by hand, run `just demo build-assets`, then
`just demo watch-assets` and `just demo serve` in separate terminals.

For a desktop window, install the [Dioxus desktop prerequisites](https://dioxuslabs.com/learn/0.7/getting_started/)
for your OS, then run:

```shell
dx serve --package dioxus-daisyui-components --bin demo --features demo --platform desktop
```

Linux needs GTK 3, WebKitGTK 4.1, and the app indicator development libraries, plus a graphical
session. Follow the [desktop smoke checklist](docs/desktop-smoke.md) in that window. `demo`
enables the shared documentation; `dx` selects `web` or `desktop`. With plain Cargo, select the
renderer explicitly, for example `cargo check --features desktop --bin demo`.

The demo is a documentation site: a sidebar of component pages, a theme switcher in the
header, and each page a list of examples shown as a preview and as the code behind it.

The switcher is the registry's own theme controller over every theme daisyUI ships, and it is what
themes the site: daisyUI reads the checked control from the document root, so the demo is themed
by the component it documents. See
[ADR-0020](docs/adr/0020-the-preview-is-themed-by-the-component-it-documents.md).

It is addressable: the path names the page and `?theme=` names the daisyUI theme to show it
under: `http://localhost:8080/components/button?theme=dark`. Both are what the sidebar and
the header's theme switcher navigate between, and a theme that is absent or unrecognised falls
back to `light`. `Theme` lists every theme daisyUI ships and `tailwind.css` asks for
`themes: all`; the two have to stay in step.

Three entries in `Theme::ALL` are marked as screenshot baselines rather than all thirty-five:
three themes per page rather than thirty-five, which keeps a run's rendering pass to minutes
and its diffs readable.

An example is one file under `src/components/<component>/docs/examples/`, holding one component.
The page renders that component and prints that file: the code tab is `include_str!` of the
same source, so a snippet cannot drift from what it documents and one that stops compiling
fails the build. See
[ADR-0009](docs/adr/0009-an-example-is-a-file-that-is-rendered-and-printed.md). The tab is
syntax-highlighted, and the highlighting is worked out over that same text when the module is
compiled, so nothing is parsed at page load. Browser builds of the demo compile tree-sitter's C
runtime for `wasm32-unknown-unknown` and need a `clang` that targets it, which `devenv.nix`
provides. Desktop builds use the native C compiler. See
[ADR-0033](docs/adr/0033-example-code-is-highlighted-at-compile-time.md). A new example
is a new file and an entry in the Component's `docs/mod.rs`; the documentation macro declares
the module, includes its source, and writes its `ExampleSection` into the generated page. The root
Registry manifest generates the demo's Component page list, so adding a member there also adds
its page to the browser-test sweep.

Because the example is where the code lives, a component's `README.md` does not restate it. Each
one opens on its introduction and then links to its demo page and its `docs/examples/`
directory, and the prose below is narrative: composition, state bridging, deviations, and the
daisyUI classes deliberately left alone. Prose still quotes a fragment where one illustrates the
argument around it. The policy test fails a README that opens on a synopsis instead. See
[ADR-0030](docs/adr/0030-a-readme-links-to-its-examples-rather-than-restating-them.md).

An example that renders a theme controller names a theme daisyUI does **not** ship: `parchment`,
`midnight`, `seafoam`. Since the demo is themed by that component, and offers every theme
daisyUI has, one naming `dark` would re-theme the site from inside the page documenting it, and
inside a screenshot baseline; `tests/browser/theme_controller.spec.ts` fails the build if one
does.

`just demo build-assets` runs the Tailwind CLI and daisyUI that `package-lock.json` pins over
`style.css` and writes `assets/style.css`, which `asset!` then bundles. That output is generated
but committed, so plain `cargo` commands that enable the demo resolve the asset in a clean
checkout. Rerun it after changing a class in RSX (`devenv up` keeps it running), and commit the
result; `just demo build` rebuilds it before bundling.

The repository root is one unpublished Cargo package. Its library exports every component from
`src/components/`, while its `demo` binary is gated behind the `demo` feature and re-exports
that library module so example imports match consumer imports. Components remain authored at the
exact path `dx` installs them to, and the demo compiles those same modules. Colocated examples
are authoring inputs only: component manifests exclude them from installs and the Cargo package
include list excludes them from the library package. See
[ADR-0025](docs/adr/0025-the-registry-is-a-root-library-with-a-gated-preview.md).

The checks are `just` recipes, and CI runs each in the devenv shell:

```shell
just fmt clippy test doc   # formatting, lints, Rust tests and documentation
just audit deny            # advisories, bans, licenses and dependency sources
just install               # install components into scratch apps and compile them
just demo test             # run the demo's native tests
just demo build            # package the site in .cloudflare/output/v1
just demo e2e              # run browser tests against the running demo
just check-browser         # the browser seam, screenshots included (local only)
```

The install seam runs against the toolchain the Registry itself builds with. `just install-closure`
installs each dependency-bearing component on its own and compiles the closure it pulls in;
`just install-registry` lists the Registry, installs all of it, and compiles the result for the
host and for `wasm32-unknown-unknown`. Both install into fresh copies of `tests/fixtures/install`
under `target/install`: a checked-in scratch app rather than one scaffolded per run, because
`dx new` drives its template through an interactive prompt and refuses to run without a TTY.

The closure check also installs each date Component independently. Their manifests enable
`time/wasm-bindgen` so installed browser consumers receive the JS clock; native consumers keep
the host clock. The fixture supplies only Dioxus, so it cannot fill in that requirement for them.

The demo's `component_pages!` invocation in `src/demo/pages/mod.rs` is the site configuration.
It names the root Registry manifest, stable Component group IDs, and default Component module. The
`registry_policy` test loads that invocation through the facade's validation library, adds this
Registry's required README sections and state-bridging vocabulary, and checks the Registry-owned
primitive dependency declaration. Generic layout, manifest, source, README, Example, group, and
page validation comes from
[`dioxus-registry-preview`](https://crates.io/crates/dioxus-registry-preview) 0.3.0.

### Browser checks

`just demo e2e` tests the running `demo:serve` process. To run the checks as CI does:

```shell
devenv up -d demo:serve
devenv processes wait
devenv shell -- just demo e2e
devenv down
```

The devenv shell sets `PLAYWRIGHT_BASE_URL` to the allocated address (default
`http://127.0.0.1:8080`). Playwright waits for Dioxus to finish compiling and for the demo
to render its catalog. Pass arguments to select tests, for example
`just demo e2e accordion.spec.ts --project chromium`. CI uploads `demo/build/playwright` on failure.
The rendering specs skip themselves here because they need a recording pass.

`just check-browser` (`scripts/check-browser.sh`) builds the demo and runs `tests/browser` against it with Playwright:
computed styles for every value of every axis, a caller's classes surviving the merge, and
focus and ARIA behaviour on chromium, firefox and webkit, plus one screenshot per component
page per theme. Everything below the builds runs in a pinned container, so Docker has to be
running.

The screenshots have no stored baselines. A run builds the demo twice (at the base commit
and at the change), records the first and compares the second against it, so what a page is
measured against is how it looked immediately before the change rather than an image somebody
remembered to renew. There is nothing to update: a rendering the change moved is a diff to
read, left in `tests/browser/test-results`.

By default the base is the commit a dirty tree sits on, and otherwise where the branch left
`main`. Name another, or reuse the recording already on disk after a failed run:

```shell
./scripts/check-browser.sh --base <ref>
./scripts/check-browser.sh --reuse
```

Browser tests live outside component directories. Colocated examples are excluded explicitly by
every component manifest, and a missing exclusion target fails the install.

### Deploying the demo

`just demo prepare-cloudflare` installs the Cloudflare CLI and Wrangler from `package-lock.json`
and bundles the site into `dist/public`. With Cloudflare authentication configured, run
one of the following commands to deploy to production or publish a named preview:

```shell
npm exec -- cf deploy
npm exec -- cf previews deploy --preview-name my-preview
```

[Deploy](.github/workflows/deploy.yaml) runs independently of [CI](.github/workflows/ci.yaml).
Each deployment job authenticates through Cloudflare STS with GitHub OIDC and runs
`just demo prepare-cloudflare` before deploying. Pushes to `main` deploy to
[daisyui-components.dioxus.cc](https://daisyui-components.dioxus.cc). Same-repository pull
requests opened by a person get a `pr-<number>` preview and a comment with the deployment links.

## Documentation

| I want to… | Start here |
|---|---|
| Find a component and try its props | [Interactive catalog](https://daisyui-components.dioxus.cc/components) |
| Understand how state maps to daisyUI selectors and which classes are omitted | [Component READMEs](src/components/), for example [Dialog](src/components/dialog/README.md) |
| Compare the registry with upstream daisyUI | [Coverage and differences](docs/daisyui-coverage.md) |
| Use the whole library instead of copying components | [Cargo library consumption](#cargo-library-consumption) |

## Platform support

| Platform | Support | Notes |
|---|---|---|
| Web (client-side WASM) | Supported | Playwright interaction and axe accessibility checks cover Chromium, Firefox and WebKit. Screenshot comparisons run on Chromium only. |
| Desktop (WebView) | Unverified | The demo has built natively on Linux. Interactive checks are still pending for each OS and WebView. See the [desktop smoke checklist](docs/desktop-smoke.md). |

Both renderers provide `document::eval` and `MountedData` for DOM access. A native build
or a Playwright WebKit run does not verify desktop interaction. There are no automated
desktop tests or desktop screenshot comparisons.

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
