use dioxus::prelude::*;

use crate::components::diff::{Diff, DiffAfter, DiffBefore, DiffResizerAppearance};

/// Compare two treatments of the same headline without image roles.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid w-full gap-3", "data-axis": "resizer",
            for resizer_appearance in DiffResizerAppearance::ALL.iter().copied() {
                Diff {
                    aria_label: if resizer_appearance == DiffResizerAppearance::Default {
                        "Poster typography"
                    } else { "Custom gutter" },
                    resizer_appearance,
                    resizer_class: if resizer_appearance == DiffResizerAppearance::None {
                        "overflow-y-scroll [scrollbar-color:auto] [&::-webkit-scrollbar]:w-4"
                    } else { "" },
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
    }
}
