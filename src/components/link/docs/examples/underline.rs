use dioxus::prelude::*;

use crate::components::link::{Link as DaisyLink, LinkUnderline};

/// A persistent underline or one revealed by the pointer.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { id: "underline", "data-axis": "underline", class: "flex gap-4",
            for underline in LinkUnderline::ALL.iter().copied() {
                DaisyLink { href: "#underline", underline, "{underline:?}" }
            }
        }
    }
}
