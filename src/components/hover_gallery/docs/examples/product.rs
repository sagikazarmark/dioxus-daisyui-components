use dioxus::prelude::*;

use crate::components::hover_gallery::HoverGallery;

/// A two-image product card keeps both colour choices in the description.
#[component]
pub fn Example() -> Element {
    rsx! {
        article { class: "card w-64 bg-base-100 shadow-sm",
            HoverGallery { id: "duo", class: "h-40",
                img {
                    src: asset!("/assets/prints/moss.svg"),
                    alt: "Moss green mountain print",
                }
                img {
                    src: asset!("/assets/prints/rose.svg"),
                    alt: "Rose pink mountain print",
                    loading: "lazy",
                }
            }
            div { class: "card-body",
                h3 { class: "card-title", "Lake diptych" }
                p { "Two archival prints in moss and rose." }
            }
        }
    }
}
