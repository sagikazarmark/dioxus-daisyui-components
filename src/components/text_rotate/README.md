# Text Rotate

Inline text that cycles through up to six entries and pauses on hover.

[Live examples](https://daisyui-components.dioxus.cc/components/text_rotate) ·
[their sources](docs/examples/)

This Presentational component renders `span.text-rotate` and the single grid
`span` inside it. Each `TextRotateItem` is a direct child of that grid. Use two
to six entries. One is static; after six daisyUI stops adding animation steps.
Extra entries remain in the DOM but may be clipped or overlap.

Clipping does not remove words from the accessibility tree. For a changing
sentence, provide a complete static equivalent and hide the decorative rotation
from assistive technology. Hover pause is not a keyboard pause control. For
essential or prolonged motion provide a static or pausable alternative.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
daisyUI counts entries with `:has()`, runs a ten-second animation by default
and pauses on hover. Reduced motion switches to discrete steps, not a stop.

## Axes

None. A duration utility such as `duration-6000` on the root sets the cycle
length through Tailwind's `--tw-duration`. Use a direct-child variant to align
the grid, and style individual entries on `TextRotateItem`.

## Deviations

The invariant inner span is automatic; callers supply the entries.

## daisyUI classes deliberately not used

None. Line height, colour and alignment are caller choices.
