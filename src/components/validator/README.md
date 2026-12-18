# Validator

Opt-in native constraint styling and hints for individual controls.

[Live examples](https://daisyui-components.dioxus.cc/components/validator) ·
[their sources](docs/examples/)

Add `VALIDATOR` to the existing control's `class` and put `ValidatorHint`
**after** it under the same parent. Give each control and its hints a separate
parent: `~` matches every later sibling, not just the next one. Associate
the hint's id with `aria_describedby`. Keep essential instructions in the
label or a permanent description as well; this hint is not a live region.

For a bare `Input`, use `class: VALIDATOR`. With a `prefix` or `suffix`,
the outer `span.input` is both the styled box and the hint's sibling. Use
`wrapper_attributes: attributes!(span { class: VALIDATOR })` instead.
Keep `aria_describedby` on the native input in both cases.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
The browser determines `:user-valid` and `:user-invalid` after interaction.
daisyUI sets `--input-color` on the opted-in element and also matches those
states on descendants via `:has()`. A non-false `aria-invalid` on the element
or a descendant triggers error paint and reveals following hints.

## Axes

`layout: ValidatorHintLayout` defaults to `Reserve` (`visibility: hidden`).
`Collapse` adds `hidden` (`display: none`); daisyUI reverts the display rule
when invalid. `Reserve` emits no utility.

## Deviations

No wrapper: the class belongs on the styled input, select, textarea or
existing styled container. The constant and Presentational hint are an
explicit alternative to producer-owned Field presentation (ADR-0038).
This is not a Field control. For producer errors use Field metadata and
`FieldError`. Combining the two can override explicit colour choices, paint
success unexpectedly or reveal two messages. No control opts in by default.

## daisyUI classes deliberately not used

None. Both `validator` and `validator-hint` are available independently.
