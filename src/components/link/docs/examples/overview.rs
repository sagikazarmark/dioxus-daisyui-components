use dioxus::prelude::*;

use crate::components::link::Link as DaisyLink;

/// An ordinary anchor in running text.
#[component]
pub fn Example() -> Element {
    rsx! {
        p {
            "Start with the "
            DaisyLink { href: "/docs/installation", "installation guide" }
            "."
        }
    }
}
