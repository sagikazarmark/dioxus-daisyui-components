use dioxus::prelude::*;

use crate::components::pagination::{Pagination, PaginationLink, PaginationSize};

/// Choose a size on each joined item.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "size", class: "flex flex-wrap items-center gap-3",
            for size in PaginationSize::ALL.iter().copied() {
                Pagination { aria_label: "Results {size:?}",
                    PaginationLink { size, href: "#result-pages", aria_label: "1: Guide", "1" }
                    PaginationLink { size, href: "#gallery-pages", aria_label: "2: Gallery", "2" }
                }
            }
        }
    }
}
