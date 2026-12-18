use dioxus::prelude::*;

use crate::components::text_rotate::{TextRotate, TextRotateItem};

/// Three words rotate once every ten seconds. Hover to pause.
#[component]
pub fn Example() -> Element {
    rsx! {
        TextRotate { id: "process", class: "text-2xl font-bold",
            TextRotateItem { "Sketch" }
            TextRotateItem { "Carve" }
            TextRotateItem { "Print" }
        }
    }
}
