use dioxus::prelude::*;

use crate::components::hover_3d::Hover3D;

/// Hover near the edges of the print to tilt it.
#[component]
pub fn Example() -> Element {
    rsx! {
        Hover3D { id: "print", class: "max-w-xs",
            figure { class: "w-64 rounded-box",
                img {
                    src: asset!("/assets/prints/ember.svg"),
                    alt: "Lake in the last light of sunset",
                }
            }
        }
    }
}
