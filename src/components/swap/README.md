# Swap

Swap two faces with a native checkbox or an external active state.

[Live examples](https://daisyui-components.dioxus.cc/components/swap) ·
[their sources](docs/examples/)

For an interactive Swap, place `SwapInput` first inside the `Swap` label, followed
by `SwapOn` and `SwapOff`. Give the input a stable accessible name. The faces are
noninteractive and `aria-hidden`: opacity alone would let both names leak into the
label. Style the container, checkbox and each face through their own attribute spreads.
The checkbox is the only control. Use Toggle for a pressed button or Switch for
switch semantics.

For externally owned state, put `SwapDisplay` and its faces inside an already named
control, or next to text conveying the state. This decorative `span` takes `active`,
has no input and does not handle activation. The owner supplies accessible state.

## Conformance

`SwapInput` is a Field-aware Native control (`Binding<bool>`). Explicit `binding`
and `meta` override Field Context, then standalone state starts at `default_value`.
`value` controls rendering. A native change writes the boolean with User origin,
calls `on_change`, commits and calls `on_commit`. Focus Exit is independent.
Field metadata, focus registration, `name`, `disabled`, `required` and global
attributes belong to the input. `form_value` is the string submitted when checked,
separate from the boolean. The decorative display has no Field contract.

## State bridging

There is no state to bridge on the native path: selectors read `:checked` and
`:indeterminate` on a preceding input. The checkbox Primitive's button and hidden
form participant do not give the faces that relationship. `default_indeterminate`
sets the DOM-only property once on an initially unchecked input. Include
`SwapIndeterminate` in that case. The browser clears it on activation; there is no
three-state cycle. `SwapDisplay` maps the caller's `active` directly to `swap-active`
(Tier 2 paint), without lifting or mirroring state.

## Axes

Both containers take `transition: SwapTransition`: the default opacity transition,
`swap-rotate` or `swap-flip`. The faces accept text, icons or other phrasing content.

## Deviations

The faces are spans so they are legal inside a label or button. Only `SwapDisplay`
accepts `active`; combining it with a checkbox would allow two conflicting sources
of visible state. Native input type and checked state are fixed by the part rather
than open to conflicting element attributes.

## daisyUI classes deliberately not used

None. The mixed face belongs to native mode, and `swap-active` to external mode.
There is no swap-specific error colour. Field validity stays on the checkbox
without opting into `validator` or a sibling `validator-hint`.
