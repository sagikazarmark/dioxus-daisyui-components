# Hover Gallery

A gallery that reveals alternative images across horizontal hover regions.

[Live examples](https://daisyui-components.dioxus.cc/components/hover_gallery) ·
[their sources](docs/examples/)

This Presentational component renders a single `figure`. Supply two to ten
direct `img` children, with their own alt text, loading and responsive attributes.
The first spans the grid. The remaining images occupy equal columns and expand
when hovered. With two images there is one hover region. daisyUI hides children
after the tenth. Put captions outside the gallery so they do not count as images.

Without hover the first image is the reliable view. There is no touch gesture
or keyboard selector. Keep essential details visible elsewhere and provide
ordinary links to any views that users must be able to reach. Opacity alone
does not hide alternate descriptions from assistive technology.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

None. Set dimensions or aspect ratio on the gallery and supply the images directly.

## Deviations

None. Neither an item wrapper nor an image data model intervenes.

## daisyUI classes deliberately not used

None. The one gallery class provides the complete effect.
