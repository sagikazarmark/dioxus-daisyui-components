use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapInput, SwapOff, SwapOn};

/// Keep the submitted string distinct from the boolean that drives the checkbox.
#[component]
pub fn Example() -> Element {
    let mut subscribed = use_signal(|| false);
    let mut locked = use_signal(|| false);
    let mut commits = use_signal(|| 0);

    rsx! {
        form { class: "flex flex-wrap items-center gap-4",
            Swap {
                SwapInput {
                    aria_label: "Weekly digest",
                    name: "digest",
                    form_value: "weekly",
                    value: ReadSignal::from(subscribed),
                    on_change: move |next| {
                        if !locked() {
                            subscribed.set(next);
                        }
                    },
                    on_commit: move |_| commits += 1,
                }
                SwapOn { "Subscribed" }
                SwapOff { "Subscribe" }
            }
            button {
                r#type: "button",
                class: "btn btn-sm",
                onclick: move |_| subscribed.set(false),
                "Unsubscribe"
            }
            button {
                class: "btn btn-sm", r#type: "button", aria_pressed: locked(),
                onclick: move |_| locked.toggle(),
                "Lock subscription"
            }
        }
        output { "Subscribed: {subscribed} · commits: {commits}" }
    }
}
