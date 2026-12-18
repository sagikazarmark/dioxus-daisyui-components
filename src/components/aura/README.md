# Aura

A rotating border light or pulsing glow around caller content.

[Live examples](https://daisyui-components.dioxus.cc/components/aura) ·
[their sources](docs/examples/)

This Presentational component renders a single `div`. Put the element to
highlight directly inside it. daisyUI positions children above both decorative
pseudo-elements and chooses a radius with `:has(> …)`: box for cards and alerts,
field for buttons, inputs and selects, selector for checkboxes, toggles and
badges. The fallback is the box radius.

Default, dual and glow use `currentColor`. Apply a text colour to the wrapper
and give the child its own foreground if needed. A duration utility on the
wrapper changes `--tw-duration`; the default is six seconds, or twenty for holo.
Pair it with `transition-none` to avoid also transitioning the wrapper's colour
and dimensions for the whole cycle when styles change.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
daisyUI animates the root angle or, for glow, the pseudo-elements. Reduced
motion quadruples the duration rather than disabling animation.

## Axes

- `appearance: AuraAppearance` selects `Default`, `Dual`, `Rainbow`, `Holo`,
  `Gold`, `Silver` or `Glow`. Each replaces the background image, so even glow
  is an alternative, not a switch to combine with another appearance.
- `size: AuraSize` independently selects padding from `aura-xs` to `aura-xl`
  (default `aura-md`).

## Deviations

None. No intermediate element separates the wrapper from the highlighted child.

## daisyUI classes deliberately not used

None. Colour and duration utilities remain with the caller.
