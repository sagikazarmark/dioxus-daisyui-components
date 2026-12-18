use dioxus::prelude::*;

use crate::components::aura::{Aura, AuraSize};

/// Each padding size around a badge.
#[component]
pub fn Example() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-6 p-3",
            "data-axis": "size",
            for size in AuraSize::ALL.iter().copied() {
                Aura { size, class: "text-primary",
                    span { class: "badge badge-neutral", "{size:?}" }
                }
            }
        }
    }
}
