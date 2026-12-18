# Megamenu

A navigation landmark with native popover panels and an active indicator.

[Live examples](https://daisyui-components.dioxus.cc/components/megamenu) ·
[their sources](docs/examples/)

Use **one** `Megamenu` at the top of a page. Its first child is the decorative
active indicator. Follow it with plain links, non-submitting buttons and
`MegamenuItem`s. Each item renders exactly two adjacent siblings with a shared
id, generated once or supplied by the caller. For trigger attributes, use
`MegamenuTrigger` and `MegamenuPanel` directly with the same unique id.
No wrapper or intervening element: `:has(+ [popover]:popover-open)` turns
the arrow, and daisyUI counts invokers and panels separately, in order.

The stylesheet assigns ten numbered anchors for panels and ten for plain
items. Keep within those limits. Names like `--mm1` and `--megamenu` are
shared even across roots with different HTML ids. Avoid additional popovers
inside panels; the selectors reach descendants. The Preview changes one
bar in place.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
The browser owns `popover="auto"`, Tab order, light dismissal, Escape and
focus restoration. daisyUI follows `:popover-open` and hover. This is native
navigation, not an ARIA menubar with roving focus.

## Axes

- `size: MegamenuSize` selects `megamenu-xs` through `megamenu-xl`, default `md`.
- `panel_width: MegamenuPanelWidth` defaults to content, `Wide` targets
  the navigation bar and `Full` spans the page.
- `direction: MegamenuDirection` defaults to horizontal. `Vertical` makes
  the whole bar a popover. Give it an id and an external invoker. For responsive
  composition use `popover: "auto"` and `max-sm:megamenu-vertical` on the
  horizontal bar, with a matching `sm:hidden` button. In vertical mode the
  panels are visible together. daisyUI dims their triggers and disables the
  pointer, but they can still take keyboard focus. The Example uses
  `open:[&>[popovertarget]]:hidden` to remove those redundant buttons
  while the bar itself is open. Put meaningful labels inside the panels.

## Deviations

The root is a named `nav` instead of a `div`. The Popover Primitive adds
its own root and dismissal model, incompatible with these sibling selectors.
Dioxus 0.7.10 exposes `popover` but needs a string key for `popovertarget`.
Use browsers with native popovers and CSS anchor positioning. Without the
latter, panel location, wide sizing and indicator alignment are not guaranteed;
there is no positioning fallback or collision detection.

## daisyUI classes deliberately not used

None. Panel content and link grouping are caller composition.
