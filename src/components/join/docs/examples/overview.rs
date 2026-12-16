use dioxus::prelude::*;

use crate::components::join::{JOIN_ITEM, Join};

/// Each button carries the item class itself.
#[component]
pub fn Example() -> Element {
    rsx! {
        Join { id: "editing", role: "group", aria_label: "Edit",
            for action in ["Cut", "Copy", "Paste"] {
                button { class: "btn {JOIN_ITEM}", r#type: "button", "{action}" }
            }
        }
    }
}
