use dioxus::prelude::*;

use crate::components::dock::{Dock, DockLink, DockSize};

/// Five sizes in normal flow with accessible, icon-only links.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid w-full max-w-md gap-3", "data-axis": "size",
            for size in DockSize::ALL.iter().copied() {
                Dock {
                    size,
                    class: "static",
                    aria_label: "Shortcuts {size:?}",
                    DockLink { href: "#destinations", aria_label: "Home", "⌂" }
                    DockLink {
                        href: "#saved",
                        aria_label: "Saved",
                        aria_current: "page",
                        "☆"
                    }
                }
            }
        }
    }
}
