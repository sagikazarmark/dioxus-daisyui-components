use dioxus::prelude::*;

use crate::components::fab::{Fab, FabTrigger};

/// Focus the plus button, then Tab through the actions. The frame contains the fixed dial.
#[component]
pub fn Example() -> Element {
    let mut created = use_signal(|| "Nothing yet");
    rsx! {
        div { class: "h-52 w-full max-w-sm transform-gpu rounded-box bg-base-200 p-4",
            output { "{created}" }
            Fab { id: "create", class: "gap-3",
                FabTrigger { class: "btn-primary", aria_label: "Create", "+" }
                for name in ["Note", "Folder"] {
                    div { key: "{name}",
                        "{name}"
                        button {
                            r#type: "button",
                            tabindex: 0,
                            class: "btn btn-circle",
                            aria_label: "New {name}",
                            onclick: move |_| created.set(name),
                            "{name.chars().next().unwrap()}"
                        }
                    }
                }
            }
        }
    }
}
