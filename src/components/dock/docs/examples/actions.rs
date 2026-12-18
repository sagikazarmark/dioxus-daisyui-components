use dioxus::prelude::*;

use crate::components::dock::{Dock, DockActive, DockButton, DockLabel};

/// Choose a view. The caller supplies both visual and accessible selection.
#[component]
pub fn Example() -> Element {
    let mut view = use_signal(|| "Grid");

    rsx! {
        div { id: "saved", class: "grid w-full max-w-md gap-2",
            p { role: "status", "Saved prints: {view}" }
            Dock { aria_label: "Saved views", class: "static bg-base-200",
                DockButton { disabled: true, "Shared" }
                for name in ["Grid", "List"] {
                    DockButton {
                        aria_pressed: view() == name,
                        active: if view() == name { DockActive::Active } else { DockActive::Default },
                        onclick: move |_| view.set(name),
                        DockLabel { "{name}" }
                    }
                }
            }
        }
    }
}
