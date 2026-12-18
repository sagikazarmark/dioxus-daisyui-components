use dioxus::prelude::*;

use crate::components::footer::{Footer, FooterDirection};

/// Branding and copyright in both directions.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid w-full gap-4", "data-axis": "direction",
            for direction in FooterDirection::ALL.iter().copied() {
                Footer { direction, class: "bg-base-200 p-4",
                    strong { "Ridgeline Press" }
                    small { "© 2026 · {direction:?}" }
                }
            }
        }
    }
}
