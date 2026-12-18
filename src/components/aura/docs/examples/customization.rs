use dioxus::prelude::*;

use crate::components::aura::{Aura, AuraAppearance};

/// A custom colour and a slower rotation around a search field.
#[component]
pub fn Example() -> Element {
    rsx! {
        Aura {
            id: "search-light",
            appearance: AuraAppearance::Dual,
            class: "text-primary transition-none duration-12000",
            input {
                class: "input text-base-content",
                aria_label: "Search prints",
                placeholder: "Search prints",
            }
        }
    }
}
