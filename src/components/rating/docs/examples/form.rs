use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption};

/// Only the required group submits. The previous score is disabled.
#[component]
pub fn Example() -> Element {
    let mut submitted = use_signal(String::new);

    rsx! {
        form {
            id: "rating-form",
            class: "grid gap-3",
            onsubmit: move |event| {
                event.prevent_default();
                if let Some(FormValue::Text(score)) = event.get_first("quality") {
                    submitted.set(score);
                }
            },
            span { id: "quality-label", "Quality (required)" }
            Rating {
                aria_labelledby: "quality-label",
                required: true,
                name: "quality",
                options: (1..=5)
                    .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                    .collect::<Vec<_>>(),
            }
            span { "Previous score" }
            Rating {
                aria_label: "Previous score",
                name: "previous",
                disabled: true,
                default_value: "4",
                options: (1..=5)
                    .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                    .collect::<Vec<_>>(),
            }
            button { r#type: "submit", class: "btn btn-sm", "Submit review" }
            output { "Submitted: {submitted}" }
        }
    }
}
