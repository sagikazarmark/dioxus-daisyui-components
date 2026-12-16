use dioxus::prelude::*;

use crate::components::pagination::{Pagination, PaginationDirection, PaginationLink};

/// Join links across or down.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "direction", class: "flex items-start gap-6",
            for direction in PaginationDirection::ALL.iter().copied() {
                Pagination { direction, aria_label: "Chapters {direction:?}",
                    PaginationLink { href: "?chapter=1", "First" }
                    PaginationLink { href: "?chapter=2", "Second" }
                }
            }
        }
    }
}
