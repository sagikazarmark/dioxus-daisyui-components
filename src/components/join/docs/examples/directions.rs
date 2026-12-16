use dioxus::prelude::*;

use crate::components::join::{JOIN_ITEM, Join, JoinDirection};

/// The same three controls arranged across or down.
#[component]
pub fn Example() -> Element {
    rsx! {
        div {
            "data-axis": "direction",
            class: "flex flex-wrap items-start gap-6",
            for direction in JoinDirection::ALL.iter().copied() {
                Join { direction,
                    for label in ["Day", "Week", "Month"] {
                        button { r#type: "button", class: "btn {JOIN_ITEM}", "{label}" }
                    }
                }
            }
        }
    }
}
