use dioxus::prelude::*;

use crate::components::stack::Stack;

/// A caller-sized stack of prints, with decorative copies behind the cover.
#[component]
pub fn Example() -> Element {
    rsx! {
        Stack { class: "w-52",
            img {
                src: asset!("/assets/prints/night.svg"),
                alt: "Moonrise over the lake",
            }
            img { src: asset!("/assets/prints/dawn.svg"), alt: "" }
            img { src: asset!("/assets/prints/lagoon.svg"), alt: "" }
        }
    }
}
