use dioxus::prelude::*;

use crate::components::dock::{Dock, DockLabel, DockLink};

/// A transformed frame contains this fixed dock. The current link paints its own bar.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "h-28 w-full max-w-md transform-gpu rounded-box bg-base-200",
            Dock {
                id: "destinations",
                aria_label: "Library",
                class: "shadow-sm",
                DockLink { href: "#destinations", aria_current: "page",
                    span { aria_hidden: "true", "⌂" }
                    DockLabel { class: "font-bold", "Home" }
                }
                DockLink { href: "#saved",
                    span { aria_hidden: "true", "☆" }
                    DockLabel { "Saved" }
                }
            }
        }
    }
}
