use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapInput, SwapOff, SwapOn};

/// A stable checkbox name with two visual labels.
#[component]
pub fn Example() -> Element {
    rsx! {
        Swap { id: "notifications", class: "text-xl font-semibold",
            SwapInput {
                aria_label: "Notifications",
                name: "notifications",
                class: "peer",
            }
            SwapOn { "On" }
            SwapOff { "Off" }
        }
    }
}
