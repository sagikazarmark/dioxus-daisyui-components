# Browser mockup

A decorative browser frame with a customizable toolbar.

[Live examples](https://daisyui-components.dioxus.cc/components/mockup_browser) ·
[their sources](docs/examples/)

Place `MockupBrowserToolbar` first, followed by any page content. The toolbar's
`::before` draws the controls. A `div` with class `input` inside it gets the
address styling and search icon without becoming a textbox.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

None. Supply borders, backgrounds, dimensions and page padding through composition.

## Deviations

This Presentational component renders no browser or iframe. The optional address
has no browser-specific class or behaviour to warrant a separate part.

## daisyUI classes deliberately not used

None. Both browser classes are represented.
