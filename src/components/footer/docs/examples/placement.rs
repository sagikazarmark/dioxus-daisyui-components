use dioxus::prelude::*;

use crate::components::footer::{Footer, FooterPlacement};

/// Center a column and its contents independently of direction.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid w-full gap-4", "data-axis": "placement",
            for placement in FooterPlacement::ALL.iter().copied() {
                Footer { placement, class: "bg-base-200 p-4",
                    div {
                        strong { "Ridgeline Press" }
                        a { class: "link", href: "/", "Home" }
                    }
                }
            }
        }
    }
}
