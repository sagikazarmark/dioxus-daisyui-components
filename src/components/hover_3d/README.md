# Hover 3D

A perspective effect that tilts one noninteractive element on hover.

[Live examples](https://daisyui-components.dioxus.cc/components/hover_3d) ·
[their sources](docs/examples/)

This Presentational component takes **one element** as its first child.
Use a figure around an image so the shine pseudo-element has a box to paint
on, or supply a card directly. Eight empty siblings occupy the outer cells
of a three-by-three grid. Multiple content siblings would shift those zones.

Do not put buttons, links or other interactive descendants under the zones:
they cover the content. Wrap the entire `Hover3D` in a named link instead.
Keep all information available without hovering.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
daisyUI reads the hovered zone with `:has()` and transforms the first child.
Reduced motion removes transitions, not the tilt itself.

## Axes

None. Set the dimensions and rounding on the content.

## Deviations

The eight decorative divs are rendered internally. They have no tab stops,
roles or labels.

## daisyUI classes deliberately not used

None. Perspective, shine and shadow come from `hover-3d`.
