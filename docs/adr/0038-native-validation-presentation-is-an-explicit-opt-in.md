# Native validation presentation is an explicit opt-in

ADR-0028 excludes daisyUI's validation classes from Field integration. That
boundary still applies. Separately, a caller relying on HTML constraint
validation can install `validator`, put `VALIDATOR` on the styled box,
and follow it with `ValidatorHint`. A bare `Input` takes `class: VALIDATOR`;
with a `prefix` or `suffix`, use `wrapper_attributes: attributes!(span {
class: VALIDATOR })` on the wrapper (ADR-0031). Keep `aria_describedby`
on the native input in either case. This narrows ADR-0028's
Registry-wide exclusion to the Field convention and control defaults.

The styled element matters. daisyUI sets `--input-color` on the element
matching `.validator:user-invalid` or `.validator:has(:user-invalid)` (and
likewise for success). An arbitrary wrapper is not necessarily the box that
consumes that variable. There is no `Validator` wrapper. The hint is a real
Presentational part: the general sibling selector reveals it, and its layout
can reserve space or collapse via the Defeatable `hidden` utility.

## Consequences

- One parent per control and its hints prevents a preceding invalid sibling
  from revealing another control's hint. The caller associates ids explicitly.
- There is no validity calculation, Binding or automatic opt-in. The browser
  decides when user validity applies. `aria-invalid` can also trigger paint,
  even on a descendant, so mixing this with producer-owned error colours and
  `FieldError` can give conflicting messages or success paint. Prefer one
  source of presentation per control.
