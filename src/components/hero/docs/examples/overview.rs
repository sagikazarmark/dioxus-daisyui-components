use dioxus::prelude::*;

use crate::components::hero::{Hero, HeroContent};

/// A centered introduction with a call to action.
#[component]
pub fn Example() -> Element {
    rsx! {
        Hero { class: "min-h-48 bg-base-200",
            HeroContent { class: "text-center",
                div {
                    h3 { class: "text-3xl font-bold", "Print the outdoors" }
                    p { class: "py-3", "Turn a favourite view into a limited edition." }
                    a { class: "btn btn-primary", href: "#collection", "View collection" }
                }
            }
        }
    }
}
