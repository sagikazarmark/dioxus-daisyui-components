use dioxus::prelude::*;

use crate::components::fab::{Fab, FabReplacement, FabTrigger};

/// A primary action takes the trigger position; a secondary action sits above it.
#[component]
pub fn Example() -> Element {
    let mut status = use_signal(|| "Draft");
    rsx! {
        div { class: "h-40 w-full max-w-sm transform-gpu rounded-box bg-base-200 p-4",
            output { "{status}" }
            Fab { id: "publish",
                FabTrigger {
                    aria_label: "Publishing actions",
                    replacement: FabReplacement::MainAction(rsx! {
                        button {
                            class: "btn btn-circle btn-primary",
                            r#type: "button",
                            tabindex: 0,
                            aria_label: "Publish",
                            onclick: move |_| status.set("Published"),
                            "✓"
                        }
                    }),
                    "…"
                }
                div {
                    button {
                        r#type: "button",
                        tabindex: 0,
                        class: "btn",
                        onclick: move |_| status.set("Saved"),
                        "Save draft"
                    }
                }
            }
        }
    }
}
