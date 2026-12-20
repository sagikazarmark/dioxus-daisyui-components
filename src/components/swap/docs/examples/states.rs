use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapIndeterminate, SwapInput, SwapOff, SwapOn};

/// A disabled checkbox and a mixed checkbox that becomes binary on activation.
#[component]
pub fn Example() -> Element {
    rsx! {
        form { class: "flex gap-6",
            Swap {
                SwapInput {
                    aria_label: "Locked",
                    name: "locked",
                    default_value: true,
                    disabled: true,
                }
                SwapOn { "Locked" }
                SwapOff { "Unlocked" }
            }
            Swap {
                SwapInput {
                    aria_label: "Select all",
                    name: "all",
                    required: true,
                    default_indeterminate: true,
                }
                SwapIndeterminate { "Some" }
                SwapOn { "All" }
                SwapOff { "None" }
            }
        }
    }
}
