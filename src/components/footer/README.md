# Footer

A page or section footer with optional column titles and centered content.

[Live examples](https://daisyui-components.dioxus.cc/components/footer) ·
[their sources](docs/examples/)

This Presentational component renders a semantic `footer`. Supply the columns directly:
daisyUI makes each child a grid. Use named navigation regions for groups of links,
and ordinary content for branding and copyright. Inside a section the footer belongs
to that section; reserve the page-level content information landmark for the site footer.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

- `direction: FooterDirection` selects `footer-vertical` (default) or `footer-horizontal`.
- `placement: FooterPlacement` adds `footer-center` with `Center`; `Default` leaves items
  start-aligned. Centering also changes grid packing: daisyUI uses dense column flow
  with vertical direction and dense row flow with horizontal direction.

## Deviations

`FooterTitle` is a `div` rather than a fixed sixth-level heading. Put a heading of
the appropriate level inside it, or use plain text for a visual label.

## daisyUI classes deliberately not used

None. Breakpoints such as `sm:footer-horizontal`, spacing and colours belong to the caller.
