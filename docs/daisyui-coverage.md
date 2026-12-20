# daisyUI coverage after Batch 5

The [official catalog](https://daisyui.com/components/) listed **68** distinct
component pages on 2026-12-20 (Registry pin: 5.8.3). The [Registry](../component.json)
lists **87** installable units. These are different denominators: one install
can supply several controls, and the Registry also ships Field integration,
add-ons and components without an upstream counterpart.

The audit compares each catalog entry with the public parts, emitted classes
and behaviour in [`src/components`](../src/components/). A standalone API or
an equivalent composition counts once. Borrowing a class inside another
component does not count. This measures component coverage, not the percentage
of individual classes, examples or styling Axes implemented.

| Classification | Upstream entries |
| --- | ---: |
| Standalone | 60 |
| Equivalent or composition | 7 |
| Partial | 1 |
| Intentionally excluded components | 0 |
| Missing | 0 |

**67 / 68 = 98.5%** counting standalone and equivalent coverage. All **68**
have a functional Dioxus counterpart. The one partial entry has no upstream
calendar stylesheet integration.

## Standalone

Catalog slugs below map to the same module with hyphens changed to underscores,
except `tab` → `tabs`.

- `accordion`, `alert`, `aura`, `avatar`, `badge`, `breadcrumbs`, `button`,
  `card`, `carousel`, `chat`, `checkbox`, `countdown`, `diff`, `dock`, `drawer`
- `fab`, `fieldset`, `file-input`, `filter`, `footer`, `hero`, `hover-3d`,
  `hover-gallery`, `indicator`, `input`, `join`, `kbd`, `label`, `link`, `list`
- `loading`, `mask`, `megamenu`, `menu`, `mockup-browser`, `mockup-code`,
  `mockup-phone`, `mockup-window`, `navbar`, `otp`, `pagination`, `progress`,
  `radial-progress`, `rating`, `select`
- `skeleton`, `stack`, `stat`, `status`, `steps`, `swap`, `tab`, `table`,
  `text-rotate`, `textarea`, `theme-controller`, `timeline`, `toast`, `tooltip`,
  `validator`

In particular, Accordion uses collapse markup with the Accordion Primitive.
Pagination supplies named navigation with joined links and buttons. Tab is
the interleaved `Tabs` composition. Select has both `Select` (listbox) and
`NativeSelect` (real select). Validator is a separately installable class
constant and sibling hint, not an implicit mode of Field controls
([ADR-0038](adr/0038-native-validation-presentation-is-an-explicit-opt-in.md)).

## Equivalent or composition

| Catalog | Registry implementation |
| --- | --- |
| Collapse | `collapsible`: `Collapsible`, trigger and content use the `collapse` family. |
| Divider | `separator`: `Separator` emits `divider` with colour, placement and orientation. |
| Dropdown | `dropdown_menu` and `popover`: positioned `dropdown-content` with a list or arbitrary content. |
| Modal | `dialog` and `alert_dialog`: Primitive-managed dialogs using `modal` and `modal-box`. |
| Radio | `radio_group`: `RadioGroup` and `RadioItem` use `radio` and Primitive checked state. |
| Range | `slider`: `Slider` and `RangeSlider` use `range` and its theme variables on Primitive parts. |
| Toggle | `switch`: `Switch` uses `toggle` for a boolean setting. The Registry's `Toggle` is a pressed button. |

## Partial coverage and remaining differences

**Calendar** is partial under this CSS integration criterion. `Calendar` and
`RangeCalendar` provide single-date and range selection, navigation and
keyboard operation. They use themed buttons and utilities. The current
[Calendar documentation](https://daisyui.com/components/calendar/) covers
Cally, React DayPicker and Vanilla Calendar Pro. The pinned 5.8.3 stylesheet
also retains legacy Pikaday selectors (`.pika-single`). None of these
integrations styles the Primitive's grid
([ADR-0022](adr/0022-daisyuis-calendar-css-styles-nobody-elses-markup.md)).

Other differences are narrower than a missing component. Button appearance
modifiers remain caller classes. Radio and Switch lack input-only size
selectors and Slider lacks native `range-vertical` paint. DropdownMenu omits
hover-only opening so visible state follows the Primitive. Drawer does not
expose the persistent `drawer-open` layout, and NativeSelect supports flat
single selection rather than option groups or multiple selection.

FAB's flower has room for four actions. Megamenu relies on native popovers,
CSS anchors and a single bar per page. These are upstream limits, not
additional interaction models implemented by the Registry.
