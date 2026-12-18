use dioxus::prelude::*;

use crate::components::stack::{Stack, StackPlacement};

/// Each placement exposes a different edge of the stack.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-6", "data-axis": "placement",
            for placement in StackPlacement::ALL.iter().copied() {
                Stack { placement, class: "h-20 w-32",
                    div { class: "grid place-items-center rounded-box bg-neutral text-neutral-content",
                        "{placement:?}"
                    }
                    div { class: "rounded-box bg-primary" }
                    div { class: "rounded-box bg-secondary" }
                }
            }
        }
    }
}
