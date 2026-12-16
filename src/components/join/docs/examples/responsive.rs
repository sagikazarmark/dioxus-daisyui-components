use dioxus::prelude::*;

use crate::components::join::{JOIN_ITEM, Join, JoinDirection};

/// An action and a link stack on narrow screens.
#[component]
pub fn Example() -> Element {
    rsx! {
        Join {
            id: "responsive-join",
            class: "lg:join-horizontal shadow-sm",
            direction: JoinDirection::Vertical,
            "data-owner": "caller",
            button { class: "btn {JOIN_ITEM}", r#type: "button", "Save" }
            a { class: "btn {JOIN_ITEM}", href: "/components", "Cancel" }
        }
    }
}
