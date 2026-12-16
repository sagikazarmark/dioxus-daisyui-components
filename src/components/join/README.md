# Join

A daisyUI group that joins the borders of adjacent controls.

[Live examples](https://daisyui-components.dioxus.cc/components/join) ·
[their sources](docs/examples/)

`Join` is a Presentational component. Place `JOIN_ITEM` in the class list of each
button, anchor, input or other bordered control. A `JoinItem` wrapper would draw a
second border while leaving the control's own corners intact.

daisyUI assigns corner and overlap variables by **direct child** position. A label
can wrap an input because the input inherits those variables. Keep one item per
direct child, and put captions or extra siblings outside the join. The element with
`join-item` consumes the variables and resets them for its children.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
The controls retain their own focus, disabled and submission behaviour. For a group of
selectable buttons with roving focus use `ToggleGroup`.

## Axes

`direction: JoinDirection` emits `join-horizontal` (default) or `join-vertical`.
A caller class such as `lg:join-horizontal` can change direction at a breakpoint.

## Deviations

The item is a class constant rather than a Compound part. It works on both native
elements and Components accepting `class` without assuming their element type.

## daisyUI classes deliberately not used

None. The root supplies `join` and both directions, and `JOIN_ITEM` supplies `join-item`.
