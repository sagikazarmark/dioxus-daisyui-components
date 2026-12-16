use dioxus::prelude::*;

use crate::components::mask::{Mask, MaskShape};

/// Every outline, filled with the same theme colour.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "shape", class: "flex flex-wrap gap-3",
            for shape in MaskShape::ALL.iter().copied() {
                Mask {
                    shape,
                    class: "size-14 bg-primary",
                    role: "img",
                    aria_label: "{shape:?}",
                    title: "{shape:?}",
                }
            }
        }
    }
}
