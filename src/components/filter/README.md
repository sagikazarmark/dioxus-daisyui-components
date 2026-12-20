# Filter

A native radio group that narrows to the chosen option until cleared.

[Live examples](https://daisyui-components.dioxus.cc/components/filter) ·
[their sources](docs/examples/)

`Filter` is a Native control. Name the `radiogroup` with `aria_label` or
`aria_labelledby` and the reset with `reset_label`. Each `FilterOption`
has a distinct nonempty form value and an accessible name that daisyUI
also paints on the button. Use its `class` and `disabled` methods for
individual choices. Group attributes and classes reach the `div`. Optional
groups can be empty. A required group rejects an empty list because there
would be no native radio to enforce the constraint.

The empty string means **no selection**. No radio is then checked and the
group contributes no form entry. Give groups distinct submission names;
unnamed groups get unique names. Use the default mode inside a larger form:
the reset radio clears only this group. A required group uses a local
non-submitting clear button instead, because even an empty checked radio
would satisfy `required`. Clearing restores native missing-value validity.
An outer form reset preserves the bound choice; reset its value in the
owner's reset handler if the application wants a different selection.

Set `standalone_form` only outside other forms. This puts the group inside
its own form with a native reset input. The form's reset event clears the
selection even when it started nonempty. The reset event, rather than a
missing radio change, synchronizes the Binding and `on_change`. Clearing
waits until the next task so even a late `preventDefault()` on the reset
event is respected. Canceling either the click or the reset leaves the
selection alone and produces no write, notification or Commit. A controlled
owner can also decline the proposed clear: the choice remains checked.
A later selection supersedes a pending reset, even if the user returns to
the same choice. A scripted reset can clear a retained selection while the
options are loading.

## Conformance

Field-aware (`Binding<String>`). Explicit `binding` and `meta` precede Field
Context and standalone state seeded by `default_value`. An explicit `value`
controls rendering; update it in `on_change`. Native selection or clear
writes with User origin, calls `on_change`, commits and calls `on_commit`
once. Programmatic value updates do not commit. A scripted `form.reset()`
on the standalone form writes with Programmatic origin.

The group carries the Field id, ARIA and data attributes. Explicit name,
required and disabled override metadata. Focus requests target the selected
enabled choice or the first enabled option. Movement between options and
reset stays internal; leaving reports Focus Exit independently of Commit.
User clearing returns focus to the first enabled option without selecting
it. Otherwise WebKit can lose focus when the reset disappears even during
keyboard selection. A scripted reset does not move focus.

## State bridging

There is no state to bridge for paint. daisyUI reads `:checked` and
`:focus-visible` with `:has()` to narrow or restore the choices. Native
arrow keys move the selection. Filtering the dataset belongs to the caller.

## Axes

None. Reset mode chooses form ownership, not styling.

## Deviations

The RadioGroup Primitive's buttons cannot supply native radio selectors.
After a clear the reset radio must also be unchecked: hiding a checked
radio can remove the whole group from Tab order. The dedicated form wraps
the group so Field attributes always reach a real `radiogroup`.
The reset radio uses `aria-labelledby` for its accessible name: in generated CSS,
`btn` would paint an `aria-label` over the `filter-reset` cross and clip it.

## daisyUI classes deliberately not used

None from Filter. There is no filter error modifier. `validator` and
`validator-hint` are separate from producer-owned Field presentation.
