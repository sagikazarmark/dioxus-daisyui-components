use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption, RatingSize};

/// Five independently named groups, from extra small to extra large.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "size", class: "flex flex-wrap items-center gap-6",
            for size in RatingSize::ALL.iter().copied() {
                Rating {
                    size,
                    aria_label: "Size {size:?}",
                    default_value: "4",
                    options: (1..=5)
                        .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                        .collect::<Vec<_>>(),
                }
            }
        }
    }
}
