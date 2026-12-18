# Code mockup

A terminal-style code block with optional line prefixes.

[Live examples](https://daisyui-components.dioxus.cc/components/mockup_code) ·
[their sources](docs/examples/)

Use one `MockupCodeLine` per `pre > code` pair. `prefix` writes `data-prefix`
on the `pre`; daisyUI draws it with `::before`, outside the selectable source.
Keep essential information in the text, since generated content may not be
announced. Ordinary text nodes preserve whitespace and escape markup. Inline
elements inside `code` are welcome too.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

None. Style a line through its `class`. Give a scrolling block `tabindex: 0`
for keyboard access to long lines.

## Deviations

The line owns its inner `code` element. This Presentational component neither
executes nor highlights code; the Preview's source tabs use separate tooling.

## daisyUI classes deliberately not used

None. Only the frame needs `mockup-code`.
