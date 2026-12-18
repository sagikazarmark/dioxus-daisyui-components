use dioxus::prelude::*;

use crate::components::mockup_browser::{MockupBrowser, MockupBrowserToolbar};

/// A decorative address bar above a print shop homepage.
#[component]
pub fn Example() -> Element {
    rsx! {
        MockupBrowser { id: "storefront", class: "w-full border border-base-300",
            MockupBrowserToolbar {
                div { class: "input min-w-0", "https://prints.example" }
            }
            div { class: "bg-base-200 p-6 text-center",
                strong { class: "text-xl", "Studio prints" }
                p { "Small editions, printed by hand." }
            }
        }
    }
}
