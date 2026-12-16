# Pagination

Joined page links and buttons in a named navigation landmark.

[Live examples](https://daisyui-components.dioxus.cc/components/pagination) ·
[their sources](docs/examples/)

`Pagination` is a Presentational component. Give its `nav` a distinct `aria_label`
and supply the visible pages as direct children. Use `PaginationLink` for destinations
and `PaginationButton` for actions, including a native `disabled` button when a
previous or next page is unavailable. A missing destination is not a disabled link.
`PaginationEllipsis` is a `span` containing the caller's gap marker, never a tab stop.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
Mark one current link or button with `aria_current: "page"`. daisyUI's button rules
match it directly, as in Tier 1. The caller owns routing, page bounds and selection.

## Axes

- `direction: PaginationDirection` on the landmark selects `join-horizontal` (default)
  or `join-vertical`.
- `size: PaginationSize` on each child selects `btn-xs` through `btn-xl` (default
  `btn-md`). Use the same size for neighbouring pages and gaps.

## Deviations

The join is a named `nav` instead of a generic `div`. The gap uses `btn-disabled`
on noninteractive text rather than announcing a button with no action. These parts
emit the complete `join`, `join-item` and `btn` classes locally: no installation of
Join or Button is needed just to share class strings.

## daisyUI classes deliberately not used

There is no pagination class. `btn-active` would duplicate current-page paint;
`btn-outline` and equal widths are caller styling. The radio example represents
a form choice, not page navigation.
