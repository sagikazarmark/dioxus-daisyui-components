use dioxus::prelude::*;

use crate::components::aura::Aura;

/// A native button remains clickable through the default border light.
#[component]
pub fn Example() -> Element {
    let mut saved = use_signal(|| false);

    rsx! {
        Aura { id: "favourite",
            button {
                class: "btn",
                r#type: "button",
                aria_pressed: saved(),
                onclick: move |_| saved.toggle(),
                if saved() {
                    "Saved"
                } else {
                    "Save print"
                }
            }
        }
    }
}
