use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapInput, SwapOff, SwapOn};

/// Keep the submitted string distinct from the boolean that drives the checkbox.
#[component]
pub fn Example() -> Element {
    let mut subscribed = use_signal(|| false);

    rsx! {
        form { class: "flex items-center gap-4",
            Swap {
                SwapInput {
                    aria_label: "Weekly digest",
                    name: "digest",
                    form_value: "weekly",
                    value: ReadSignal::from(subscribed),
                    on_change: move |next| subscribed.set(next),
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
        }
    }
}
