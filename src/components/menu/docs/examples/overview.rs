use dioxus::prelude::*;

use crate::components::menu::{Menu, MenuItem, MenuTitle};

/// A named navigation landmark with a current page, a section title and a disabled action.
#[component]
pub fn Example() -> Element {
    rsx! {
        nav { aria_label: "Workspace",
            Menu { id: "workspace", class: "w-56 bg-base-200 rounded-box",
                MenuTitle { class: "text-base-content", "Projects" }
                MenuItem {
                    a { href: "/components/menu", aria_current: "page", "Overview" }
                }
                MenuItem {
                    button { r#type: "button", disabled: true, "Archive" }
                }
                MenuItem {
                    a { href: "/components",
                        svg {
                            class: "size-4",
                            view_box: "0 0 16 16",
                            fill: "currentColor",
                            "aria-hidden": "true",
                            path { d: "M1 1h6v6H1zM9 1h6v6H9zM1 9h6v6H1zM9 9h6v6H9z" }
                        }
                        "Components"
                        span { class: "badge badge-sm", "New" }
                    }
                }
            }
        }
    }
}
