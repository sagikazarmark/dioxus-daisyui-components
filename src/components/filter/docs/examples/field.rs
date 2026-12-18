use dioxus::prelude::*;
use dioxus_field::{Binding, FieldContext, FieldMetaValues, use_field_meta_state};

use crate::components::field::{Field, FieldDescription};
use crate::components::filter::{Filter, FilterOption};

/// The Field supplies the Binding, form name, description and focus request.
#[component]
pub fn Example() -> Element {
    let surface = use_signal(|| "matte".to_owned());
    let binding: Binding<String> = surface.into();
    let meta = use_field_meta_state(FieldMetaValues {
        name: Some("finish".into()),
        ..FieldMetaValues::default()
    });
    let context = use_hook(move || FieldContext::new(binding).with_meta(meta));
    let focus = context.focus_request();
    rsx! {
        div { class: "grid gap-3",
            Field { context,
                span { id: "finish-label", "Finish" }
                Filter {
                    aria_labelledby: "finish-label",
                    reset_label: "Clear finish",
                    options: vec![FilterOption::new("gloss", "Gloss"), FilterOption::new("matte", "Matte")],
                }
                FieldDescription { "Choose the paper surface." }
            }
            button {
                class: "btn btn-sm", r#type: "button",
                onclick: move |_| { focus.request(); },
                "Focus finish"
            }
            output { "Finish: {surface}" }
        }
    }
}
