use dioxus::prelude::*;

use crate::components::mockup_code::{MockupCode, MockupCodeLine};

/// A shell prompt outside the selectable command.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupCode { id: "command", class: "w-full",
            MockupCodeLine { prefix: "$", "cargo check" }
        }
    }
}
