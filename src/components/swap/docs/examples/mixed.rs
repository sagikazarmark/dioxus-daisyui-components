use dioxus::prelude::*;

use crate::components::swap::{
    Swap, SwapIndeterminate, SwapIndeterminateAppearance, SwapInput, SwapOff, SwapOn, SwapTransition,
};

/// Activate each mixed checkbox to switch to ordinary checked and unchecked faces.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex gap-8",
            for transition in SwapTransition::ALL.iter().copied() {
                Swap { transition,
                    SwapInput { aria_label: "All items {transition:?}", default_indeterminate: true }
                    SwapIndeterminate { "Some" }
                    SwapOn { "All" }
                    SwapOff { "None" }
                }
            }
        }
        div { "data-axis": "mixed", class: "flex gap-8",
            for appearance in SwapIndeterminateAppearance::ALL.iter().copied() {
                Swap { transition: SwapTransition::Flip,
                    SwapInput { aria_label: "Selection {appearance:?}", default_indeterminate: true }
                    SwapIndeterminate {
                        appearance,
                        class: if appearance == SwapIndeterminateAppearance::None { "transform-none" } else { "" },
                        "Partial"
                    }
                    SwapOn { "All" }
                    SwapOff { "None" }
                }
            }
        }
    }
}
