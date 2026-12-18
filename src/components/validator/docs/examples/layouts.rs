use dioxus::prelude::*;

use crate::components::validator::{VALIDATOR, ValidatorHint, ValidatorHintLayout};

/// Independent groups keep a failed pattern from revealing another hint.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-start gap-4", "data-axis": "layout",
            for layout in ValidatorHintLayout::ALL.iter().copied() {
                div {
                    label { r#for: "code-{layout:?}", class: "block", "{layout:?}: three uppercase letters" }
                    input {
                        class: "input {VALIDATOR}",
                        id: "code-{layout:?}",
                        aria_describedby: "hint-{layout:?}",
                        pattern: "[A-Z]{{3}}",
                        required: true,
                    }
                    ValidatorHint { id: "hint-{layout:?}", layout, "Use a code like SEA." }
                }
            }
        }
    }
}
