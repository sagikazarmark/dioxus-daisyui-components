use dioxus::prelude::*;

use crate::components::validator::{VALIDATOR, ValidatorHint};

/// A styled container can follow a nested number input. A textarea can opt in directly.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-start gap-4",
            div {
                label { class: "input {VALIDATOR}",
                    "Copies (1–10)"
                    input {
                        r#type: "number", min: 1, max: 10, required: true,
                        aria_describedby: "copies-hint",
                    }
                }
                ValidatorHint { id: "copies-hint", "Choose between 1 and 10 copies." }
            }
            div {
                label { class: "block", r#for: "message", "Gift message (at least five characters)" }
                textarea {
                    id: "message", class: "textarea {VALIDATOR}", minlength: 5, required: true,
                    aria_describedby: "message-hint",
                }
                ValidatorHint { id: "message-hint", "Write at least five characters." }
            }
        }
    }
}
