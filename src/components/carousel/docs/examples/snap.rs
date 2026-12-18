use dioxus::prelude::*;

use crate::components::carousel::{Carousel, CarouselItem, CarouselSnap};

/// Several cards in view with start, center or end alignment.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid w-full max-w-sm gap-4", "data-axis": "snap",
            for snap in CarouselSnap::ALL.iter().copied() {
                Carousel {
                    snap,
                    class: "w-full gap-3",
                    aria_label: "{snap:?} aligned editions",
                    for number in 1..=5 {
                        CarouselItem { class: "w-2/5",
                            div { class: "card w-full bg-base-200 p-4",
                                strong { "{snap:?}" }
                                "Edition {number}"
                            }
                        }
                    }
                }
            }
        }
    }
}
