# Phone mockup

A phone frame with a clipped display and decorative camera.

[Live examples](https://daisyui-components.dioxus.cc/components/mockup_phone) ·
[their sources](docs/examples/)

Give `MockupPhone` one `MockupPhoneDisplay`. They use daisyUI's aspect ratio,
maximum width and rounded corners. A direct `img` covers the display; wrap an
image in another element to lay it out as part of an application instead.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.

## Axes

None. Set border colour on the frame and background on the display. Constrain
the containing block to show the device at a smaller scale.

## Deviations

The camera is empty, decorative and shares a grid cell with the display.
`MockupPhone` renders it first and hides it from assistive technology. This
Presentational component does not simulate a viewport.

## daisyUI classes deliberately not used

None. All three phone classes are represented.
