# daisyUI components for Dioxus demo

**Try [daisyUI components for Dioxus](../../README.md) under different themes and see the Rust behind each preview.**

Browse the catalog in your browser. You can interact with each example
before deciding which components to add to your app.

[Live demo](https://daisyui-components.dioxus.cc/components) · [Project](../../README.md) · [Documentation](../../README.md#documentation)

[![Button colors and sizes from XS to XL in the component catalog](../../docs/images/preview.png)](https://daisyui-components.dioxus.cc/components/button)

## Try it

1. Open [Button](https://daisyui-components.dioxus.cc/components/button) and compare the color variants.
2. Choose **Dark** in the theme switcher. The colors change, and the URL now includes `?theme=dark`.
3. Open **Code** on an example to see the component props. Switch back to **Preview** to try it again.
4. Share the [dark version](https://daisyui-components.dioxus.cc/components/button?theme=dark) to show someone the same theme.

## Examples

| Example | What to try | Source |
|---|---|---|
| [Button](https://daisyui-components.dioxus.cc/components/button) | Compare clicks on enabled and disabled buttons | [Rust](../components/button/docs/examples/interactive.rs) |
| [Checkbox](https://daisyui-components.dioxus.cc/components/checkbox) | Compare checked, unchecked and mixed states | [Rust](../components/checkbox/docs/examples/states.rs) |
| [Tabs](https://daisyui-components.dioxus.cc/components/tabs) | Switch tabs and watch the active panel change | [Rust](../components/tabs/docs/examples/panels.rs) |
| [Dialog](https://daisyui-components.dioxus.cc/components/dialog) | Open the dialog and dismiss it with Escape | [Rust](../components/dialog/docs/examples/overview.rs) |
| [Schemaform](https://daisyui-components.dioxus.cc/components/schemaform_daisyui) | Clear the display name and submit to see validation messages | [Rust](../components/schemaform_daisyui/docs/examples/overview.rs) |

Browse the [full catalog](https://daisyui-components.dioxus.cc/components)
for more components. Each example lives alongside its component in
[`src/components/`](../components/).

## Run locally

Install [devenv](https://devenv.sh/getting-started/) and run this from the
repository root:

```bash
devenv up demo:serve
```

Open `/components` at the address printed by the server. It takes the first
available port starting at 8080. The stylesheet watcher runs alongside it.

### Desktop

To try the catalog in a native window, follow the
[desktop setup instructions](../../docs/desktop-smoke.md#run-it).
Interaction in a desktop WebView is still unverified.

## Further reading

- [Install a component in your app](../../README.md#quick-start)
- [Use the library through Cargo](../../README.md#use-the-library-through-cargo)
