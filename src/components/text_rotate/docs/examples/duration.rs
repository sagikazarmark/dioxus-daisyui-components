use dioxus::prelude::*;

use crate::components::text_rotate::{TextRotate, TextRotateItem};

/// Six centered entries in a six-second cycle.
#[component]
pub fn Example() -> Element {
    rsx! {
        TextRotate {
            id: "editions",
            class: "duration-6000 text-xl [&>span]:justify-items-center",
            for colour in ["Dawn", "Lagoon", "Frost", "Night", "Rose", "Amber"] {
                TextRotateItem { "{colour}" }
            }
        }
    }
}
