use dioxus::prelude::*;

use crate::components::hover_gallery::HoverGallery;

/// Move across the print to preview three other colours.
#[component]
pub fn Example() -> Element {
    rsx! {
        HoverGallery {
            id: "proofs",
            class: "aspect-[8/5] max-w-xs rounded-box",
            aria_label: "Lake print proofs",
            img { src: asset!("/assets/prints/dawn.svg"), alt: "Lake at dawn" }
            img { src: asset!("/assets/prints/night.svg"), alt: "Indigo night" }
            img {
                src: asset!("/assets/prints/lagoon.svg"),
                alt: "Turquoise lagoon",
            }
            img { src: asset!("/assets/prints/amber.svg"), alt: "Amber sunset" }
        }
    }
}
