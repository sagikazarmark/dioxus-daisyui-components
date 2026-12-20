# Rating

A native radio rating with whole or half masks and optional clearing.

[Live examples](https://daisyui-components.dioxus.cc/components/rating) ·
[their sources](docs/examples/)

`Rating` is a Native control. Give the group an `aria_label` or `aria_labelledby`
and supply one `RatingOption` per score, in increasing order. Each option has its
own accessible name and a distinct nonempty **string** value. `"2.5"` means exactly
that in the Binding and in form data. Use the option's `disabled` or `class` method
to disable a choice or change its fill. Global attributes and classes reach the group.

The browser groups radios by form and name. Each unnamed Rating gets a unique
submission name; use distinct explicit names for predictable form keys. A required
group starts invalid when nothing is selected. An optional `clear_label` adds a
transparent but operable radio before the first score. Selecting it submits an empty
string. Explain this target to sighted users or provide a visible external reset.
Required groups omit it: even an empty-valued checked radio satisfies HTML `required`.

## Conformance

Field-aware (`Binding<String>`). Explicit `binding` and `meta` win over Field
Context, then standalone state seeded by `default_value`. An explicit `value` is
the rendered source. Native change writes with User origin, calls `on_change`,
then commits and calls `on_commit` once. Programmatic updates do neither.
If the owner declines a selection or clear, the radios return to the rendered
value without another write or Commit. A native form reset preserves that
current value, including standalone changes. `default_value` seeds the Binding
only at mount. Reset the owner's value explicitly to restore an earlier score.

The group carries the Field id, ARIA and data attributes. Explicit name, disabled
and required override metadata on the native controls. A focus request targets
the enabled selected score or first enabled score. Arrowing between radios cancels
the pending Focus Exit; leaving reports it independently of Commit. Use a visible
label referenced by `aria_labelledby`, since `div` is not HTML-labelable.

## State bridging

There is no state to bridge for paint. The browser supplies `:checked` and daisyUI
fills that radio and its preceding siblings. Metadata reports validity but there is
no rating error class to emit. Neither lifted nor mirrored styling state is needed.

## Axes

- `size: RatingSize` selects `rating-xs` through `rating-xl`, default `rating-md`.
- `shape: RatingShape` chooses a star, bold star, heart or circle.
- `precision: RatingPrecision` uses whole shapes by default. `Half` emits `rating-half`
  and assigns `mask-half-1` and `mask-half-2` to successive pairs in reading order.
  Supply a label and value for each half. The clear target never counts toward a pair.

## Deviations

The RadioGroup Primitive renders buttons with `aria-checked`. Although the CSS
recognizes that attribute, the buttons cannot provide native grouped validation
or submission. The Registry's RadioGroup adds separate form inputs, which would
also be styled by `.rating *`. Here each choice is exactly one direct radio input.
Mask class literals are local so the control installs independently.

## daisyUI classes deliberately not used

All rating classes are represented. The read-only illustration with `aria-current`
is not a form control. Other decorative masks belong to Mask. `validator` and
`validator-hint` would mix browser validity styling with producer-owned Field errors.
