# Mask

A daisyUI mask for images and other content.

[Live examples](https://daisyui-components.dioxus.cc/components/mask) ·
[their sources](docs/examples/)

`Mask` is a Presentational component. Its `div` clips everything painted in its box,
including its own background. Size the box and content together. For an image, put
the source, alternative text and loading attributes on the `img` itself.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

- `shape: MaskShape` is required. Choose a squircle, heart, vertical or horizontal
  hexagon, decagon, pentagon, diamond, circle, regular or bold star, or a triangle
  pointing up, down, left or right.
- `half: MaskHalf` defaults to `Full`. `Start` and `End` double the mask's width
  and position it at opposite edges, reversed in RTL. They do not resize the box.

## Deviations

The upstream examples put the classes directly on an image. The selectors do not
require an image or style a descendant, so there is no image-specific part. For a
single unwrapped image the same Axis `class()` values work alongside `mask` on `img`.

## daisyUI classes deliberately not used

None. All fourteen shapes and both half modifiers are supported.
