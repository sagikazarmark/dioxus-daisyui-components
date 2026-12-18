# Carousel

A focusable strip of content with native scrolling and CSS scroll snapping.

[Live examples](https://daisyui-components.dioxus.cc/components/carousel) ·
[their sources](docs/examples/)

This Presentational component renders a focusable `div` with the group role.
Name it with `aria_label` or `aria_labelledby`. Put `CarouselItem` elements directly
inside it so they are non-shrinking flex items. Constrain the scrolling dimension
and size the items to create overflow. The explicit `tabindex="0"` makes keyboard
scrolling reachable even in browsers that skip scroll containers by default.

For fragment links, use document-unique IDs on items. The browser may scroll
the page as well as the strip to bring a target into view. Avoid nesting carousels:
alignment selectors reach descendant items.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
The browser scrolls and daisyUI snaps. Smooth scrolling applies only without
a reduced-motion preference. There is no autoplay or pagination state.

## Axes

- `direction: CarouselDirection` selects `Horizontal` (default) or `Vertical`.
- `snap: CarouselSnap` aligns each item to `Start` (default), `Center` or `End`.

## Deviations

The root adds group semantics and a tab stop. The ScrollArea Primitive would
write inline overflow and scrollbar styles over daisyUI's rules. Native scroll
snap needs neither a selected index nor custom pointer or keyboard handling.

## daisyUI classes deliberately not used

None. Item widths, gaps and navigation links are caller choices.
