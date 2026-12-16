use dioxus::prelude::*;

use crate::components::menu::{Menu, MenuDirection, MenuItem};

/// The same links in a sidebar and a horizontal strip.
#[component]
pub fn Example() -> Element {
    rsx! {
        div {
            "data-axis": "direction",
            class: "flex flex-wrap items-start gap-4",
            for direction in MenuDirection::ALL.iter().copied() {
                Menu { direction, class: "bg-base-200 rounded-box",
                    MenuItem {
                        a { href: "/", "Home" }
                    }
                    MenuItem {
                        a { href: "/docs/installation", "Install" }
                    }
                }
            }
        }
    }
}
