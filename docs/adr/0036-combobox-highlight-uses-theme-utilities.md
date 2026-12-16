# The combobox highlight uses theme utilities

This supersedes only the choice of `data-[highlighted=true]:menu-focus` in ADR-0021.
In daisyUI 5.8.3 `menu-focus` is nested under `.menu`. The generated stylesheet still
styles an ordinary `.menu-focus`, but Tailwind no longer emits the attribute variant.
The browser test caught the result: the active descendant moved without a visible highlight.

Keep the Bridged utility on `ComboboxOptionAppearance`. Use the menu's base-content colour
and 10% fill on highlighted, unselected options, leaving `menu-active` to paint the selection.
In forced colours an inset outline identifies the highlighted option. `None` emits nothing.
Focus stays in the input and the Primitive remains the only owner of the highlight.
