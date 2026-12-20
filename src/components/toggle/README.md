# Toggle

A button that stays pressed, styled with daisyUI's `btn` classes, wrapping the
`dioxus-primitives` toggle.

[Live examples](https://daisyui-components.dioxus.cc/components/toggle) ·
[their sources](docs/examples/)

One toggle is one button. A row of them that behave as a set (one pressed at a time, or several,
joined into a single shape) is the toggle group instead; this is the case where the control
stands on its own, next to whatever else the caller wrote.

## State bridging

**Tier 1** on the pressed state. daisyUI styles `.btn[aria-pressed="true"]` just like
`btn-active`. The Primitive sets that attribute on the button, so there is no modifier
to emit and no reason to lift state (ADR-0006). `pressed`, `default_pressed` and
`on_pressed_change` go straight to the Primitive. It uses the caller's value when controlled
and keeps its own value otherwise.

Switching `pressed` to `None` reveals the Primitive's fallback. It starts at
the **mount-time** `Some` value, or `default_pressed` if uncontrolled at mount.
Every user proposal updates that fallback, even while controlled; later
programmatic `Some` updates do not. Before the move to Tier 1 the fallback
always started at `default_pressed`. Callers relying on that difference
should set the desired value explicitly and keep control.

The disabled state is not bridged and does not need to be: the primitive sets the `disabled`
attribute on the `button`, and daisyUI's rule is `.btn:disabled`. It is a native attribute rather
than an ARIA one, so it is not Tier 1 either; there is nothing to bridge.

## Axes

- `color: ToggleColor`: `btn-neutral`, `btn-primary`, `btn-secondary`, `btn-accent`, `btn-info`,
  `btn-success`, `btn-warning`, `btn-error`.
- `size: ToggleSize`: `btn-xs`, `btn-sm`, `btn-lg`, `btn-xl`.

Both are the button component's axes, with the class strings duplicated rather than depended on:
cross-Component dependencies are for public composition, while the Tailwind contract requires
every one of these classes to be a literal in the file that emits it.

`ToggleColor::Default` emits nothing, which is daisyUI's uncoloured button. `ToggleSize::Default`
emits nothing and renders at the same size as `btn-md`.

Both enums expose `ALL`, listing every value of the axis. The preview iterates it to render every
axis value and the browser specs assert computed styles over the same rendered set.

## Deviations

**The toggle takes focus on click.** That is the primitive's, not this component's: Safari and
Firefox on macOS do not focus a `button` on click, and the primitive sets focus explicitly to
match what the other primitive libraries do. At rest the pressed fill shows the state.
During keyboard focus daisyUI's `:focus-visible` paint takes precedence over that fill,
just as it does with `btn-active`. The focus ring and `aria-pressed` remain available.

## daisyUI classes deliberately not used

- `btn-active`: forcing the active look would keep the button dark even when released.
- `swap`, `swap-on`, `swap-off`, `swap-active`, `swap-rotate`, `swap-flip`: daisyUI's other
  answer for a control with two states, which swaps one child for another as the state changes.
  It is not exposed because it is markup rather than paint: it wants a `swap-on` child and a
  `swap-off` child that the caller writes, and this component would then be emitting `swap-active`
  for a structure it cannot see. A caller who wants it has the state in their own hands (they can
  control `pressed`) and passes `swap-active` through `class`, which concatenates.
- `btn-outline`, `btn-soft`, `btn-dash`, `btn-ghost`, `btn-link`, `btn-wide`, `btn-block`,
  `btn-square`, `btn-circle`: the button component's other looks, not exposed here for the same
  reason they are not exposed there: a caller reaches them through `class`, which concatenates.
  `btn-square` and `btn-circle` in particular are what an icon toggle wants.
- `btn-disabled`: daisyUI's class for a button that only looks disabled. The primitive sets the
  native attribute, which daisyUI styles and which also makes the button inert; the class would
  say the same thing to the eye and nothing to anybody else.
- The responsive prefixes daisyUI generates for the colour and size classes (`sm:btn-lg` and the
  rest): a caller reaches those through `class`, which concatenates.
