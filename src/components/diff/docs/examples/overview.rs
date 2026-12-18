use dioxus::prelude::*;

use crate::components::diff::{Diff, DiffAfter, DiffBefore};

/// Drag the divider or Tab through the figure to compare two editions.
#[component]
pub fn Example() -> Element {
    rsx! {
        Diff {
            id: "editions",
            aria_label: "Lake study, before and after sunset",
            class: "aspect-video max-w-md",
            DiffBefore { aria_label: "Reveal the night edition",
                img {
                    src: asset!("/assets/prints/dawn.svg"),
                    alt: "Golden sky above a red ridge",
                }
            }
            DiffAfter { title: "Night edition",
                img {
                    src: asset!("/assets/prints/night.svg"),
                    alt: "Moon above a purple ridge",
                }
            }
        }
    }
}
