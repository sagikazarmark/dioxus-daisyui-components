# Menu

A daisyUI navigation list with nested and collapsible submenus.

[Live examples](https://daisyui-components.dioxus.cc/components/menu) ·
[their sources](docs/examples/)

`Menu` is a Presentational component over `ul.menu`. Use a labelled `nav` around it
when the list is a landmark. `MenuTitle` and `MenuItem` are direct `li` children.
Put a native or router link, button or disclosure directly inside `MenuItem`. Icons
and badges go inside the action, not between it and the list item.

`MenuSubmenu` is a plain nested `ul`. Place it after a link for a persistent branch,
or after `summary` inside `details` for a collapsible one. Keep each `details` directly
inside its `li`. In paged mode daisyUI hides the other rows, renders the open
summary as a back control and reveals the child list. Use a meaningful summary:
the default visual “Back” comes from CSS, not a change of accessible name.

## State bridging

There is no state to bridge because the component has no state; neither Tier applies.
The caller's `aria-current="page"` gets active paint directly, like Tier 1. The
browser owns `:focus-visible`, `disabled` and `details[open]`.

## Axes

- `direction: MenuDirection` selects vertical (default) or horizontal.
- `size: MenuSize` selects `menu-xs` through `menu-xl`, defaulting to `menu-md`.
- `layout: MenuLayout` uses ordinary disclosures by default or `menu-paged` for
  one level at a time.

## Deviations

This is ordinary list navigation with native Tab order, not a `menu` widget. Menubar
and DropdownMenu supply different keyboard and dismissal models. No disclosure
wrapper is necessary: native `details` and `summary` already accept the caller's
content, attributes and initial open state.

## daisyUI classes deliberately not used

- `menu-active` and `menu-focus`: current-page semantics and actual keyboard focus
  already paint the entry. Simulating either visually would not set that state.
- `menu-disabled`: pointer suppression on `li` cannot disable a keyboard action.
  Use a real disabled button or replace a missing destination with plain text.
- `menu-dropdown`, `menu-dropdown-toggle`, `menu-dropdown-show`: the scripted
  disclosure alternative would duplicate the browser's open state.
