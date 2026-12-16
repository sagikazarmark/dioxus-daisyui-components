use dioxus::prelude::*;

use crate::components::join::{JOIN_ITEM, Join};

/// A wrapped search input, a filter and a submit button share a form.
#[component]
pub fn Example() -> Element {
    rsx! {
        form { method: "get", action: "/components/join",
            Join { id: "joined-search",
                label {
                    input {
                        class: "input w-28 {JOIN_ITEM}",
                        name: "q",
                        aria_label: "Query",
                        placeholder: "Search",
                    }
                }
                select {
                    class: "select w-24 {JOIN_ITEM}",
                    name: "scope",
                    aria_label: "Scope",
                    option { "All" }
                    option { "Files" }
                }
                button { class: "btn {JOIN_ITEM}", r#type: "submit", "Find" }
            }
        }
    }
}
