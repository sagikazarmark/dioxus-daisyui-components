use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::components::input::Input;
use crate::components::validator::{VALIDATOR, ValidatorHint};

/// A styled container can follow a nested number input. A textarea can opt in directly.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-start gap-4",
            div {
                label { class: "block", r#for: "copies", "Copies (1–10)" }
                Input {
                    id: "copies", r#type: "number", min: 1, max: 10, required: true,
                    suffix: rsx! { "copies" },
                    wrapper_attributes: attributes!(span { class: VALIDATOR }),
                    aria_describedby: "copies-hint",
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
