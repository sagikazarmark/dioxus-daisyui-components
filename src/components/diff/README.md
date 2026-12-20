# Diff

A resizable comparison of two images or blocks of content.

[Live examples](https://daisyui-components.dioxus.cc/components/diff) ·
[their sources](docs/examples/)

This Presentational component renders a `figure`. Give it an accessible name
and a height or aspect ratio. Put `DiffBefore` first and `DiffAfter` second,
each with a single element inside. daisyUI positions those elements absolutely
at the full figure width and clips the first. Wrap plain text in an element
and keep controls outside the comparison.

Drag the centre handle in browsers with native horizontal resize. Keyboard
focus on the figure reveals mostly the first item; Tab to the first item to
reveal mostly the second. Use a group name on that tab stop to explain the
change. Touch browsers may lack a draggable resize handle; daisyUI uses
alternate focus rules on iOS and coarse-pointer Firefox, reversing the split.
Reduced motion removes the transition.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

`resizer_appearance: DiffResizerAppearance` defaults to the hover scrollbar
gutter described below. `None` emits no utilities. Supply replacement
classes on `resizer_class`; without a usable scrollbar width, Linux WebKit
can lose the native drag target. The browser owns the split; dimensions
and aspect ratio are caller classes.

## Deviations

The invariant empty `diff-resizer` is appended internally. On hover its
invisible scrollbar reserves a native resize corner in Linux WebKit. The
gutter matches daisyUI's clipped handle; the visible divider stays on the
second item. The first item is a focusable group; neither item assumes an
image role. Native image alternatives
and real text remain available without repeating the content in wrapper labels.

## daisyUI classes deliberately not used

None. The figure, both items and the resizer retain their upstream order.
