use dioxus::prelude::*;

use crate::components::stack::Stack;

/// Four cards share three visible layers.
#[component]
pub fn Example() -> Element {
    rsx! {
        Stack { id: "proofs", class: "h-28 w-56", title: "Four print proofs",
            for number in 1..=4 {
                div { class: "card justify-center bg-primary text-primary-content text-center",
                    strong { "Proof {number}" }
                    "Lake series"
                }
            }
        }
    }
}
