use dioxus::prelude::*;

use crate::components::diff::{Diff, DiffAfter, DiffBefore};

/// Compare two treatments of the same headline without image roles.
#[component]
pub fn Example() -> Element {
    rsx! {
        Diff {
            aria_label: "Poster typography",
            class: "aspect-[3/1] max-w-sm rounded-box",
            DiffBefore { aria_label: "Reveal bold type",
                p { class: "grid place-items-center bg-base-200 font-serif text-3xl",
                    "RIDGELINE"
                }
            }
            DiffAfter {
                p { class: "grid place-items-center bg-neutral text-neutral-content font-bold text-3xl",
                    "RIDGELINE"
                }
            }
        }
    }
}
