use dioxus::prelude::*;

use crate::components::mockup_code::{MockupCode, MockupCodeLine};

/// Numbered source with a highlighted line, indentation and horizontal scrolling.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupCode { id: "source", class: "w-full max-w-md", tabindex: 0,
            MockupCodeLine { prefix: "1", "<article>" }
            MockupCodeLine { prefix: "2", id: "highlight", class: "bg-warning text-warning-content",
                "    <h2>Light & shadow</h2>"
            }
            MockupCodeLine { prefix: "3",
                "    <p>A collection of landscape prints from the northern shores.</p>"
            }
            MockupCodeLine { prefix: "4", "</article>" }
        }
    }
}
