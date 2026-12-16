use dioxus::prelude::*;

use crate::components::mask::{Mask, MaskShape};

/// The image keeps its alternative text inside a caller-sized mask.
#[component]
pub fn Example() -> Element {
    let landscape = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 96 96'%3E%3Cpath fill='%237dd3fc' d='M0 0h96v96H0z'/%3E%3Ccircle cx='58' cy='28' r='14' fill='%23fef08a'/%3E%3Cpath fill='%230f766e' d='M0 66L30 32l30 36 22-24 14 16v36H0z'/%3E%3C/svg%3E";

    rsx! {
        Mask { shape: MaskShape::Squircle, class: "size-24", id: "landscape",
            img { src: landscape, alt: "The sun above two mountain peaks" }
        }
    }
}
