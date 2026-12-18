use dioxus::prelude::*;

use crate::components::hover_gallery::HoverGallery;

/// All ten editions, with nine hover regions.
#[component]
pub fn Example() -> Element {
    rsx! {
        HoverGallery { id: "series", class: "max-w-md rounded-box",
            for (name, image) in [
                ("dawn", asset!("/assets/prints/dawn.svg")),
                ("night", asset!("/assets/prints/night.svg")),
                ("lagoon", asset!("/assets/prints/lagoon.svg")),
                ("amber", asset!("/assets/prints/amber.svg")),
                ("lilac", asset!("/assets/prints/lilac.svg")),
                ("moss", asset!("/assets/prints/moss.svg")),
                ("dusk", asset!("/assets/prints/dusk.svg")),
                ("frost", asset!("/assets/prints/frost.svg")),
                ("rose", asset!("/assets/prints/rose.svg")),
                ("ember", asset!("/assets/prints/ember.svg")),
            ] {
                img { src: image, alt: "Lake series, {name} palette" }
            }
        }
    }
}
