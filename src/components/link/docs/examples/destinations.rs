use dioxus::prelude::*;

use crate::components::link::Link as DaisyLink;

/// An external resource and a downloadable note.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-4",
            DaisyLink {
                id: "external-link",
                class: "font-bold",
                href: "https://daisyui.com/",
                target: "_blank",
                rel: "noopener noreferrer",
                "daisyUI "
                span { aria_hidden: "true", "↗" }
            }
            DaisyLink { href: "data:text/plain,Hello", download: "hello.txt", "Download note" }
        }
    }
}
