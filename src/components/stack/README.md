# Stack

A stack of overlapping elements with a choice of four exposed edges.

[Live examples](https://daisyui-components.dioxus.cc/components/stack) ·
[their sources](docs/examples/)

This Presentational component renders a single `div`. Put one element per layer
directly inside it. The first is in front (z-index 3), the second just behind
(2, 90% opacity). The third and all subsequent children share one grid area at
70% opacity; later siblings paint over earlier ones in that area. They do not
add more steps to the stack. Covered content remains in the document, so avoid
obscuring controls or information users need to read.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

`placement: StackPlacement` selects `Bottom` (default), `Top`, `Start` or `End`.
Start and end follow the grid's writing direction. Set the stack dimensions
on the root; daisyUI sizes the layers to their grid areas.

## Deviations

None. The caller's elements are the grid items; no item wrapper is needed.

## daisyUI classes deliberately not used

None. Cards, backgrounds and shadows are caller content and styling.
