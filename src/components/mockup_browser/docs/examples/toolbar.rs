use dioxus::prelude::*;

use crate::components::mockup_browser::{MockupBrowser, MockupBrowserToolbar};

/// A tab title in place of the address and a full-bleed page.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupBrowser { class: "w-full max-w-md bg-base-200",
            MockupBrowserToolbar { id: "tab-title", class: "font-bold", "Sunset collection" }
            img {
                src: asset!("/assets/prints/ember.svg"),
                class: "h-40 w-full object-cover",
                alt: "Lake at sunset",
            }
        }
    }
}
