use dioxus::prelude::*;

use crate::components::fab::{Fab, FabFocusAppearance, FabReplacement, FabTrigger};

/// A primary action takes the trigger position; a secondary action sits above it.
#[component]
pub fn Example() -> Element {
    let mut status = use_signal(|| "Draft");
    let mut focus = use_signal(FabFocusAppearance::default);
    rsx! {
        div { class: "flex gap-2", "data-axis-triggers": "focus",
            for mode in FabFocusAppearance::ALL.iter().copied() {
                button {
                    r#type: "button", class: "btn btn-sm", aria_pressed: focus() == mode,
                    onclick: move |_| focus.set(mode),
                    if mode == FabFocusAppearance::Default { "Default outline" } else { "Custom outline" }
                }
            }
        }
        div { class: "h-40 w-full max-w-sm transform-gpu rounded-box bg-base-200 p-4",
            output { "{status}" }
            Fab { id: "publish",
                FabTrigger {
                    aria_label: "Publishing actions",
                    focus_appearance: focus(),
                    replacement_class: if focus() == FabFocusAppearance::None {
                        "peer-focus-visible/fab:outline-4 peer-focus-visible/fab:outline-offset-4"
                    } else { "" },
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
