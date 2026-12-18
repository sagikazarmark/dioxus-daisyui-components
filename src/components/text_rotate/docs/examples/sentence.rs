use dioxus::prelude::*;

use crate::components::text_rotate::{TextRotate, TextRotateItem};

/// A static sentence replaces the decorative words for screen readers and reduced motion.
#[component]
pub fn Example() -> Element {
    rsx! {
        p {
            "Made for "
            span { class: "motion-safe:sr-only", "artists, designers and collectors." }
            TextRotate { aria_hidden: "true", class: "motion-reduce:hidden",
                TextRotateItem { class: "font-bold", "artists." }
                TextRotateItem { class: "italic", "designers." }
                TextRotateItem { class: "underline", "collectors." }
            }
        }
    }
}
