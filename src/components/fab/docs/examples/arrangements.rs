use dioxus::prelude::*;

use crate::components::fab::{Fab, FabArrangement, FabReplacement, FabTrigger};

/// Compare a stack with a quarter circle. Click the cross or Tab away to close.
#[component]
pub fn Example() -> Element {
    let mut arrangement = use_signal(FabArrangement::default);
    let mut zoom = use_signal(|| 100);
    rsx! {
        div { class: "grid w-full max-w-sm gap-3",
            div { class: "flex gap-2", "data-axis-triggers": "arrangement",
                for mode in FabArrangement::ALL.iter().copied() {
                    button {
                        r#type: "button",
                        class: "btn btn-sm",
                        aria_pressed: arrangement() == mode,
                        onclick: move |_| arrangement.set(mode),
                        "{mode:?}"
                    }
                }
            }
            div { class: "h-60 transform-gpu rounded-box bg-base-200 p-4",
                output { "Zoom: {zoom}%" }
                Fab { id: "zoom", arrangement: arrangement(),
                    FabTrigger {
                        aria_label: "Zoom controls",
                        class: "btn-secondary",
                        replacement: FabReplacement::Close(rsx! {
                            span { class: "btn btn-circle btn-neutral", "×" }
                        }),
                        "±"
                    }
                    for (label, icon, change) in [("Zoom in", "+", 10), ("Reset zoom", "↺", 0), ("Zoom out", "−", -10)] {
                        div {
                            button {
                                r#type: "button",
                                tabindex: 0,
                                class: "btn btn-circle",
                                aria_label: label,
                                onclick: move |_| {
                                    if change == 0 { zoom.set(100) } else { zoom += change }
                                },
                                "{icon}"
                            }
                        }
                    }
                }
            }
        }
    }
}
