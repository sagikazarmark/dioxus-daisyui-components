# Dock

Bottom navigation with native links, action buttons and optional labels.

[Live examples](https://daisyui-components.dioxus.cc/components/dock) ·
[their sources](docs/examples/)

This Presentational component renders a named `nav`. Place `DockLink` and
`DockButton` directly inside it: daisyUI lays out each child and draws its active
bar with `::after`. Add an icon and optional `DockLabel` inside the control. Give
icon-only items an accessible name. Buttons default to `type="button"` and support
native `disabled`. A routing link can also go directly inside the landmark.

The dock is fixed to the viewport bottom. Reserve space below the page content.
On iOS the host must include `viewport-fit=cover` in its viewport meta tag;
daisyUI accounts for `env(safe-area-inset-bottom)` in height and padding.
The Preview contains the fixed example with a transformed ancestor and uses
the caller's `static` utility for rows of docks.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
Use `aria_current: "page"` on the current link. daisyUI matches the caller's
attribute directly. For a toggle action the caller supplies `aria_pressed`
alongside any active styling.

## Axes

- `size: DockSize` on the landmark selects `dock-xs` through `dock-xl` (default `dock-md`).
- `active: DockActive` on links and buttons adds `dock-active` with `Active`.
  `Default` adds nothing. Visual emphasis alone conveys no semantic state.

## Deviations

The root is a named navigation landmark instead of a generic container. Native
Tab order and activation apply; there is no menu or roving focus.

## daisyUI classes deliberately not used

None. The host chooses icons, colours, routing and viewport metadata.
