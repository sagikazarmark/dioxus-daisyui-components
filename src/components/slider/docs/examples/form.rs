use dioxus::prelude::*;
use dioxus_field::{FieldMetaValues, use_field_meta_state};

use crate::components::slider::Slider;

#[component]
pub fn Example() -> Element {
    let mut speed = use_signal(|| 1.75);
    let mut commits = use_signal(|| 0_u32);
    let mut include = use_signal(|| true);
    let mut meta = use_field_meta_state(FieldMetaValues {
        name: Some("speed".into()),
        ..Default::default()
    });

    rsx! {
        form { class: "flex flex-wrap items-center gap-2",
            Slider {
                label: "Playback speed",
                meta,
                name: if include() { "playback_speed" } else { "" },
                min: 0.5,
                max: 3.0,
                step: 0.25,
                value: Some(speed()),
                on_change: move |next| {
                    if next <= 2.0 {
                        speed.set(next);
                    }
                },
                on_commit: move |()| commits += 1,
            }
            output { "{speed}× · Commits: {commits}" }
            button { r#type: "button", class: "btn btn-sm", onclick: move |_| speed.set(1.0),
                "Normal speed"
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
        }
    }
}
