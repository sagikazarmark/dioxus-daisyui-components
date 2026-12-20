# FAB / Speed Dial

Floating actions revealed by focus, stacked vertically or fanned out.

[Live examples](https://daisyui-components.dioxus.cc/components/fab) ·
[their sources](docs/examples/)

Place `FabTrigger` first. Give it a name, especially for an icon. Follow it
with one direct child per action. A row can include text and a named button.
Use `type="button"` for actions in forms. Keep explicit `tabindex` on action
buttons **inside** a row: with a replacement, daisyUI fades every direct
child carrying that attribute. In WebKit an explicit zero helps pointer
activation retain focus even when motion is reduced.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
`:focus-within` reveals actions, including on Tab. Hidden actions have
`visibility: hidden`. Focus moving outside closes the dial. No expanded
attribute, Escape handler or focus trap is supplied.

## Axes

`arrangement: FabArrangement` defaults to `Vertical`. `Flower` fans out **at
most four** actions. daisyUI hides additional children; neither the trigger
nor its replacement counts. Motion preferences suppress the transitions.

`FabTrigger`'s `focus_appearance: FabFocusAppearance` defaults to a visible
keyboard outline on either replacement. `None` emits no focus utilities.
Supply a visible alternative through `replacement_class`, using
`peer-focus-visible/fab:` to follow the trigger's structural `peer/fab`.

## Deviations

Upstream uses a focusable `div` with `role="button"` because Safari need not
focus a clicked button. The role alone adds no Space or Enter activation.
This Presentational component uses a native non-submitting button with explicit
`tabindex="0"`: it matches the first-child selector and takes pointer focus
in tested WebKit. Opening is by focus, not a toggle on activation.

`FabReplacement` puts either a `Close` decoration or a `MainAction` wrapper
second. Close is a pointer target to shed focus; supply only noninteractive
content. Keyboard users Tab out. Both replacements show the keyboard focus
outline while daisyUI makes the focused trigger transparent. Fixed positioning
is unchanged; Preview frames use a transform.

## daisyUI classes deliberately not used

None. Button colours and sizes are caller classes.
