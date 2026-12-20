use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapIndeterminate, SwapInput, SwapOff, SwapOn, SwapTransition};

/// A checked value takes precedence over the mixed default, even when disabled.
#[component]
pub fn Example() -> Element {
    rsx! {
        form { class: "flex gap-6",
            div { "data-axis": "checked-transition", class: "flex gap-6",
                for transition in SwapTransition::ALL.iter().copied() {
                    Swap { transition,
                        SwapInput {
                            aria_label: "Locked {transition:?}",
                            name: "locked",
                            default_value: true,
                            default_indeterminate: true,
                            disabled: true,
                        }
                        SwapIndeterminate { "Mixed" }
                        SwapOn { "Locked" }
                        SwapOff { "Unlocked" }
                    }
                }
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
