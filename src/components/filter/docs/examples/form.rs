use dioxus::prelude::*;

use crate::components::filter::{Filter, FilterOption};

/// Clearing a choice leaves the search query alone. Disabled choices do not submit.
#[component]
pub fn Example() -> Element {
    let mut result = use_signal(String::new);
    rsx! {
        form {
            id: "search-prints",
            class: "grid gap-3",
            onsubmit: move |event| {
                event.prevent_default();
                if let Some(FormValue::Text(stock)) = event.get_first("stock") {
                    result.set(stock);
                }
            },
            input { class: "input", aria_label: "Search", name: "q", placeholder: "Print title" }
            Filter {
                name: "stock",
                required: true,
                aria_label: "Availability",
                reset_label: "Clear availability",
                options: vec![FilterOption::new("stocked", "In stock"), FilterOption::new("order", "Preorder")],
            }
            Filter {
                disabled: true,
                name: "shipping",
                default_value: "local",
                aria_label: "Shipping",
                reset_label: "Clear shipping",
                options: vec![FilterOption::new("local", "Local"), FilterOption::new("world", "Worldwide")],
            }
            button { class: "btn", r#type: "submit", "Search prints" }
            output { "Submitted: {result}" }
        }
    }
}
