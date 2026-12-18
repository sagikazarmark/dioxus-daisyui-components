use dioxus::prelude::*;

use crate::components::mockup_window::MockupWindow;

/// A compact notes window with a contrasting title bar.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupWindow { id: "notes", class: "w-full max-w-sm bg-base-300",
            article { class: "bg-base-200 p-6",
                strong { "Exhibition checklist" }
                ul { class: "list-inside list-disc",
                    li { "Frame the prints" }
                    li { "Hang the labels" }
                }
            }
        }
    }
}
