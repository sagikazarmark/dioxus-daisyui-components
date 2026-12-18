use dioxus::prelude::*;

use crate::components::dock::{Dock, DockActive, DockLink};

/// Explicit active styling for links without a current page.
#[component]
pub fn Example() -> Element {
    rsx! {
        Dock {
            aria_label: "Featured collections",
            class: "static max-w-md",
            "data-axis": "active",
            for active in DockActive::ALL.iter().copied() {
                if active == DockActive::Active {
                    DockLink { active, href: "#saved", "Saved" }
                } else {
                    DockLink { active, href: "#destinations", "Home" }
                }
            }
        }
    }
}
