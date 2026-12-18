use dioxus::prelude::*;

use crate::components::input::Input;
use crate::components::validator::{VALIDATOR, ValidatorHint};

/// Enter an incomplete address and leave the field, then try a valid email.
#[component]
pub fn Example() -> Element {
    rsx! {
        div {
            label { r#for: "email", class: "block", "Email (required)" }
            Input {
                id: "email",
                class: VALIDATOR,
                r#type: "email",
                required: true,
                aria_describedby: "email-hint",
            }
            ValidatorHint { id: "email-hint", class: "font-medium",
                "Enter a complete email address."
            }
        }
    }
}
