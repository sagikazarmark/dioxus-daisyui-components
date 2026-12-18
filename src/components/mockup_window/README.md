# Window mockup

A decorative window frame for application content.

[Live examples](https://daisyui-components.dioxus.cc/components/mockup_window) ·
[their sources](docs/examples/)

`MockupWindow` places the caller's children directly below the title bar.
The three dots are daisyUI's `::before` and its shadows, with no tab stops.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

None. Choose dimensions, borders and backgrounds through `class` and supply
the content layout inside.

## Deviations

None. This Presentational component is a single `div`.

## daisyUI classes deliberately not used

None. The frame uses `mockup-window`.
