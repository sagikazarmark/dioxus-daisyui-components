use dioxus::prelude::*;

use crate::components::carousel::{Carousel, CarouselItem};

/// Full-width images with ordinary fragment links.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid w-full max-w-sm gap-3",
            Carousel {
                id: "prints",
                aria_label: "Lake prints",
                class: "w-full rounded-box",
                CarouselItem { id: "print-dawn", class: "w-full",
                    img {
                        class: "w-full",
                        src: asset!("/assets/prints/dawn.svg"),
                        alt: "Lake at dawn",
                    }
                }
                CarouselItem { id: "print-night", class: "w-full",
                    img {
                        class: "w-full",
                        src: asset!("/assets/prints/night.svg"),
                        alt: "Lake at night",
                    }
                }
            }
            div { class: "flex justify-center gap-3",
                a { class: "btn btn-sm", href: "#print-dawn", "Dawn" }
                a { class: "btn btn-sm", href: "#print-night", "Night" }
            }
        }
    }
}
