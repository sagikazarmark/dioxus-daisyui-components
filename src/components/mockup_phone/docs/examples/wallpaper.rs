use dioxus::prelude::*;

use crate::components::mockup_phone::{MockupPhone, MockupPhoneDisplay};

/// A custom frame and a local print as edge-to-edge wallpaper.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "w-full max-w-60",
            MockupPhone { id: "wallpaper", class: "border-primary",
                MockupPhoneDisplay { id: "screen",
                    img { src: asset!("/assets/prints/ember.svg"), alt: "Sunset over a lake" }
                }
            }
        }
    }
}
