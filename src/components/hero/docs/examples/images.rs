use dioxus::prelude::*;

use crate::components::hero::{Hero, HeroContent};

/// Place a print on either side of the copy using flex utilities.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { id: "collection", class: "grid gap-3",
            for (layout, name, print) in [
                ("sm:flex-row", "Daybreak", asset!("/assets/prints/dawn.svg")),
                ("sm:flex-row-reverse", "Moonrise", asset!("/assets/prints/night.svg")),
            ] {
                Hero { class: "bg-base-200",
                    HeroContent { class: "flex-col {layout}",
                        img {
                            class: "w-44 rounded-box",
                            src: print,
                            alt: "{name} over a mountain lake",
                        }
                        div {
                            h3 { class: "text-xl font-bold", "{name}" }
                            p { "Lake series · archival paper" }
                        }
                    }
                }
            }
        }
    }
}
