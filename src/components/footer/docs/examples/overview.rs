use dioxus::prelude::*;

use crate::components::footer::{Footer, FooterTitle};

/// A vertical footer that switches to columns on wider screens.
#[component]
pub fn Example() -> Element {
    rsx! {
        Footer { id: "site-footer", class: "sm:footer-horizontal bg-base-200 p-6",
            div {
                strong { "Ridgeline Press" }
                small { "© 2026 Ridgeline Press" }
            }
            nav { aria_labelledby: "explore",
                FooterTitle { id: "explore", class: "tracking-wide opacity-100",
                    h3 { "Explore" }
                }
                a { class: "link", href: "/components", "Components" }
                a { class: "link", href: "/docs/installation", "Installation" }
            }
            nav { aria_label: "Social links",
                FooterTitle { class: "opacity-100",
                    h3 { "Community" }
                }
                a { class: "link", href: "https://github.com/sagikazarmark", "GitHub" }
            }
        }
    }
}
