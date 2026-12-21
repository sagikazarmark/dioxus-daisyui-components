use dioxus::prelude::*;
use dioxus_field::{FieldMetaValues, use_field_meta_state};

use crate::components::select::{Select, SelectList, SelectOption, SelectTrigger, SelectValue};

#[component]
pub fn Example() -> Element {
    let options = [(5_u32, "Standard"), (2, "Express"), (1, "Overnight")];
    let mut days = use_signal(|| None::<u32>);
    let mut commits = use_signal(|| 0_u32);
    let mut include = use_signal(|| true);
    let mut meta = use_field_meta_state(FieldMetaValues {
        name: Some("delivery".into()),
        ..Default::default()
    });

    rsx! {
        form { class: "flex flex-wrap items-center gap-2 pb-40",
            Select::<u32> {
                meta,
                name: if include() { "delivery_days" } else { "" },
                form_value: |days: u32| days.to_string(),
                value: Some(days.into()),
                on_change: move |next| {
                    if next != Some(1) {
                        days.set(next);
                    }
                },
                on_commit: move |()| commits += 1,
                SelectTrigger { aria_label: "Delivery",
                    SelectValue { placeholder: "Choose delivery" }
                }
                SelectList {
                    for (index, (value, label)) in options.into_iter().enumerate() {
                        SelectOption::<u32> { key: "{value}", value, index, text_value: label,
                            "{label}"
                        }
                    }
                }
            }
            button { r#type: "button", class: "btn btn-sm", onclick: move |_| days.set(None),
                "Clear"
            }
            button {
                r#type: "button",
                class: "btn btn-sm",
                onclick: move |_| meta.set_disabled(!meta.disabled()),
                if meta.disabled() { "Enable" } else { "Disable" }
            }
            label { class: "label",
                input { r#type: "checkbox", checked: include(), onchange: move |_| include.toggle() }
                "Include in form"
            }
            output { "Commits: {commits}" }
        }
    }
}
