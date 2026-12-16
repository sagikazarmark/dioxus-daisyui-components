use dioxus::prelude::*;

use crate::components::mask::{Mask, MaskShape};

/// Text and background belong to the caller.
#[component]
pub fn Example() -> Element {
    rsx! {
        Mask {
            shape: MaskShape::Circle,
            class: "size-12 bg-neutral text-neutral-content text-center leading-12",
            "data-owner": "caller",
            "JD"
        }
    }
}
