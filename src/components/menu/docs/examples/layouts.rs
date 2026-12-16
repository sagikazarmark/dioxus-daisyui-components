use dioxus::prelude::*;

use crate::components::menu::{Menu, MenuItem, MenuLayout, MenuSubmenu};

/// Native details expands in place or opens a page with a back control.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "layout", class: "flex flex-wrap items-start gap-4",
            for layout in MenuLayout::ALL.iter().copied() {
                Menu { layout, class: "w-56 rounded-box bg-base-200",
                    MenuItem {
                        a { href: "/", "Home" }
                    }
                    MenuItem {
                        details {
                            summary { "Guides" }
                            MenuSubmenu {
                                MenuItem {
                                    a { href: "/docs/installation", "Installation" }
                                }
                                MenuItem {
                                    a { href: "/components", "Components" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
