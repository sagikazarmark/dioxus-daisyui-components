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
`SwapInput`'s `default_indeterminate` is separate: seed it only when
initially unchecked. Native activation clears it, even on a rejected change.
Assigning `checked` does not, so rendering `true` must clear it too. Queue
the clear from that render: a parent effect can render `false` again before
a child effect reads the latest value. Reset leaves this property alone.
This decision does not apply to browser-owned state such as ThemeController.

Filter's dedicated form additionally proposes a clear after an uncanceled
reset. A reset-button activation commits with User origin; `form.reset()`
writes with Programmatic origin and does not commit. The native event must
finish propagating: a later listener can still cancel it, and Dioxus's
`default_action_enabled()` cannot see cancellation by native listeners.
Observe each reset locally and check that same event in the next task.
Stopping propagation can bypass a delegated handler without canceling the
reset. A script running during click dispatch does not consume the native
activation that follows dispatch.

Snapshot the **revision** of the controlling `ReadSignal` during dispatch.
An option can be absent and an earlier write need not have rendered yet.
A later radio change or signal notification supersedes the reset. This
includes a return to the original choice before the next render. Once a
clear is accepted, other pending resets cannot clear it again; a rejected
proposal leaves another reset free to propose its own clear.

Replacing the controlling signal also supersedes a reset, even if the new
owner holds the same choice. Dioxus can retarget a `ReadSignal` prop in
place without notifying readers when the values agree. Keep the source
intact across the private form boundary and check its subscription: a
fresh `ReadSignal` wrapper around the same signal is not a new owner.

The boundary is what the owner publishes. For example, given
`let view = use_memo(move || scene());` with `scene` initially `"lake"`,
reset the form and call `scene.set("city".into()); scene.set("lake".into());`
before the memo runs. Dioxus 0.7.10 compares the recomputed result with
the previous one and never notifies readers of `view`. Neither `value`
nor `Binding::read` exposes the memo's inputs. Passing `scene` directly
instead publishes both writes, including when rendering is batched.
