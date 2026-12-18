use dioxus::prelude::*;

use crate::components::carousel::{Carousel, CarouselDirection, CarouselItem};

/// Scroll a strip of notes horizontally or vertically.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-4", "data-axis": "direction",
            for direction in CarouselDirection::ALL.iter().copied() {
                Carousel {
                    direction,
                    class: "h-32 w-56 gap-2",
                    aria_label: "{direction:?} notes",
                    for name in ["Sketch", "Carve", "Ink", "Print"] {
                        CarouselItem { class: "h-full w-full items-center justify-center rounded-box bg-base-200",
                            "{direction:?} · {name}"
                        }
                    }
                }
            }
        }
    }
}
