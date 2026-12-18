use dioxus::prelude::*;

use crate::components::aura::{Aura, AuraAppearance};

/// Six alternative light patterns alongside the default.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-6 p-3", "data-axis": "appearance",
            for appearance in AuraAppearance::ALL.iter().copied() {
                Aura { appearance,
                    div { class: "card bg-base-100 px-5 py-3", "{appearance:?}" }
                }
            }
        }
    }
}
