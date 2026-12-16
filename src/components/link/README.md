# Link

A native anchor with independent daisyUI colour and underline styles.

[Live examples](https://daisyui-components.dioxus.cc/components/link) ·
[their sources](docs/examples/)

`Link` is a Presentational component over an `a` with a required `href`. The browser
owns navigation, keyboard activation, downloads and opening new tabs. `target`, `rel`,
`download` and global attributes reach that anchor; `onclick` receives its native event.

Import `Link as DaisyLink` when using the Dioxus router prelude. The router's `Link`
requires a router context even for external destinations. For client-side routes, use
that Component directly with `class: "link"` and the Axis `class()` values. Never nest
one link inside another.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
The browser supplies `:hover` and `:focus-visible`.

## Axes

- `color: LinkColor` inherits by default or selects Neutral, Primary, Secondary, Accent,
  Info, Success, Warning or Error. Choose a background that contrasts with the link.
- `underline: LinkUnderline` keeps the standard underline (`Always`) or uses `link-hover`
  (`Hover`). In running text, keep links distinguishable without relying on colour alone.

## Deviations

Unlike the destination-free styling samples, the anchor requires a destination so it is
a link in the tab order and accessibility tree.

## daisyUI classes deliberately not used

None. The base, hover modifier and all eight colours are available.
