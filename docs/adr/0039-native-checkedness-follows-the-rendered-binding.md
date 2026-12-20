# Native checkedness follows the rendered Binding

Rating, SwapInput and Filter render a Binding or explicit value onto native
inputs. The browser changes `checked` before reporting a user change. If
the owner declines the proposal, Dioxus 0.7 sees no attribute difference.
Schedule a refresh and write the live property as a volatile attribute.
This is reconciliation, not another write, Commit or Focus Exit.

Native form reset copies `defaultChecked` into `checked` without a change
event. Following Filter's caller-owned form convention, keep `defaultChecked`
(`initial_checked` in Dioxus) equal to the **current** rendered value too.
This applies equally to disabled, controlled, Field-bound and standalone
controls. `default_value` initializes standalone state once. The form owner
can explicitly restore its model; unrelated native inputs reset normally.
`SwapInput`'s `default_indeterminate` is separate: the browser clears that
one-shot property on activation. Reset does not replay the mixed state.
This decision does not apply to browser-owned state such as ThemeController.

Filter's dedicated form additionally proposes a clear after an uncanceled
reset. A reset-button activation commits with User origin; `form.reset()`
writes with Programmatic origin and does not commit. The native event must
finish propagating: a later listener can still cancel it, and Dioxus's
`default_action_enabled()` cannot see cancellation by native listeners.
Observe the form locally and check the event in the next task. Snapshot
the current Binding or explicit value during dispatch, even if its option
is absent or a change has not rendered yet. Discard the proposal if
the owner changed the value or a later radio change occurred, even if the
user returned to the original choice.
