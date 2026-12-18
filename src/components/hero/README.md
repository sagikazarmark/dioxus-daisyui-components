# Hero

A grid that layers introductory content over an optional background and overlay.

[Live examples](https://daisyui-components.dioxus.cc/components/hero) ·
[their sources](docs/examples/)

This Presentational component places its direct children in the same grid cell.
Put an optional `HeroOverlay` before `HeroContent`, not inside it. The overlay covers
the background and the isolated flex container paints above it. Use a decorative
background only when the text stands alone; give meaningful images their own alt text.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

None. Set dimensions and background on `Hero`, and arrange the content with caller
classes on `HeroContent`. Choose headings to suit the surrounding page.

## Deviations

The empty overlay is decorative. No heading, action or image is built in.

## daisyUI classes deliberately not used

None. Full-screen height and centred text are choices in the upstream examples.
