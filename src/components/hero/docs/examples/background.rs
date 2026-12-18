use dioxus::prelude::*;

use crate::components::hero::{Hero, HeroContent, HeroOverlay};

/// A decorative background, overlay and a foreground card in the same grid cell.
#[component]
pub fn Example() -> Element {
    let print = asset!("/assets/prints/lagoon.svg");

    rsx! {
        Hero { id: "lake", class: "min-h-64", background_image: "url({print})",
            HeroOverlay { id: "shade", class: "opacity-75" }
            HeroContent { id: "foreground", class: "text-center",
                article { class: "card bg-base-100 p-6 shadow-sm",
                    h3 { class: "text-xl font-bold", "Lake series" }
                    p { "Ten studies in colour" }
                }
            }
        }
    }
}
