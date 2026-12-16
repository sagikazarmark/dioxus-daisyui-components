use dioxus::prelude::*;

use crate::components::mask::{Mask, MaskHalf, MaskShape};

/// The half masks are half as wide as the full heart.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "half", class: "flex gap-4",
            for half in MaskHalf::ALL.iter().copied() {
                Mask {
                    shape: MaskShape::Heart,
                    half,
                    class: if half == MaskHalf::Full { "size-16 bg-secondary" } else { "h-16 w-8 bg-secondary" },
                    role: "img",
                    aria_label: "{half:?} heart",
                }
            }
        }
    }
}
