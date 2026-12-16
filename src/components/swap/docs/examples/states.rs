use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapIndeterminate, SwapInput, SwapOff, SwapOn};

/// A disabled checkbox and a mixed checkbox that becomes binary on activation.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex gap-6",
            Swap {
                SwapInput {
                    aria_label: "Locked",
                    default_value: true,
                    disabled: true,
                }
                SwapOn { "Locked" }
                SwapOff { "Unlocked" }
            }
            Swap {
                SwapInput { aria_label: "Select all", default_indeterminate: true }
                SwapIndeterminate { "Some" }
                SwapOn { "All" }
                SwapOff { "None" }
            }
        }
    }
}
