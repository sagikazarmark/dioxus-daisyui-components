use dioxus::prelude::*;

use crate::components::mockup_window::MockupWindow;

/// A bordered window with a caller-sized content area.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupWindow { id: "window", class: "w-full border border-base-300",
            p { class: "grid h-40 place-items-center border-t border-base-300", "Ready to print" }
        }
    }
}
