use dioxus::prelude::*;

use crate::components::mockup_code::{MockupCode, MockupCodeLine};

/// Combine prompts, output markers, inline formatting and an unprefixed summary.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupCode { id: "session", class: "w-full",
            MockupCodeLine { prefix: "❯", "cargo test" }
            MockupCodeLine { prefix: ">", "running " strong { "3 tests" } }
            MockupCodeLine { class: "bg-success text-success-content", "3 passed" }
        }
    }
}
