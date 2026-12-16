use dioxus::prelude::*;

use crate::components::menu::{Menu, MenuItem, MenuSubmenu};

/// A persistent second level beneath a parent link.
#[component]
pub fn Example() -> Element {
    rsx! {
        Menu { id: "nested-menu",
            MenuItem { class: "font-medium",
                a { href: "/components", "Components" }
                MenuSubmenu { aria_label: "Navigation components",
                    MenuItem {
                        a { href: "/components/navbar", "Navbar" }
                    }
                    MenuItem {
                        a { href: "/components/breadcrumbs", "Breadcrumbs" }
                    }
                }
            }
        }
    }
}
