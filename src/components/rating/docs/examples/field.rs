use dioxus::prelude::*;
use dioxus_field::{Binding, FieldContext, FieldMetaValues, use_field_meta_state};

use crate::components::field::{Field, FieldDescription};
use crate::components::rating::{Rating, RatingOption};

/// Field supplies the name, required state, description and focus target.
#[component]
pub fn Example() -> Element {
    let score = use_signal(|| String::from("2"));
    let binding: Binding<String> = score.into();
    let meta = use_field_meta_state(FieldMetaValues {
        name: Some("book".into()),
        required: true,
        ..FieldMetaValues::default()
    });
    let context = use_hook(move || FieldContext::new(binding).with_meta(meta));
    let focus = context.focus_request();

    rsx! {
        div { class: "grid gap-3",
            Field { context,
                span { id: "book-label", "Book score" }
                Rating {
                    aria_labelledby: "book-label",
                    options: (1..=5)
                        .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                        .collect::<Vec<_>>(),
                }
                FieldDescription { "Choose a score from one to five." }
            }
            button {
                r#type: "button",
                class: "btn btn-sm",
                onclick: move |_| {
                    focus.request();
                },
                "Focus score"
            }
            output { "Book: {score}" }
        }
    }
}
