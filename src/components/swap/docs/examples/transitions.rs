use dioxus::prelude::*;

use crate::components::swap::{Swap, SwapInput, SwapOff, SwapOn, SwapTransition};

/// The same icon pair with the default fade, rotation and flip.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "transition", class: "flex gap-8",
            for transition in SwapTransition::ALL.iter().copied() {
                Swap { transition, class: "text-3xl",
                    SwapInput { aria_label: "Night mode {transition:?}" }
                    SwapOn { "☾" }
                    SwapOff { "☀" }
                }
            }
        }
    }
}
