use dioxus::prelude::*;

use crate::components::mockup_phone::{MockupPhone, MockupPhoneDisplay};

/// Arrange cover art and track information as a music player.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "w-full max-w-60",
            MockupPhone { class: "border-secondary",
                MockupPhoneDisplay { class: "grid content-center gap-3 bg-base-100 p-6",
                    small { "Now playing" }
                    figure { img { class: "rounded-box", src: asset!("/assets/prints/amber.svg"), alt: "" } }
                    strong { "Golden hour" }
                    progress { class: "progress progress-primary", aria_label: "Track progress", value: 42, max: 100 }
                }
            }
        }
    }
}
