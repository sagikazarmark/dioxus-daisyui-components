use dioxus::prelude::*;

use crate::components::menu::{Menu, MenuItem, MenuSize};

/// The size applies to the action inside each list item.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "size", class: "flex flex-wrap items-start gap-2",
            for size in MenuSize::ALL.iter().copied() {
                Menu { size, class: "bg-base-200 rounded-box",
                    MenuItem {
                        a { href: "/components", "{size:?}" }
                    }
                }
            }
        }
    }
}
