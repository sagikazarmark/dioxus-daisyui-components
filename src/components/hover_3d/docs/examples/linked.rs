use dioxus::prelude::*;

use crate::components::hover_3d::Hover3D;

/// One link surrounds the entire card, including its hover zones.
#[component]
pub fn Example() -> Element {
    rsx! {
        a { href: "#print", class: "inline-block rounded-box",
            Hover3D { id: "pass",
                div { class: "card h-36 w-64 justify-between bg-neutral p-5 text-neutral-content",
                    strong { "Ridgeline Press" }
                    span { "View the sunset print →" }
                }
            }
        }
    }
}
