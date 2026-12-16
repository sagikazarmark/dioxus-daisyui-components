use dioxus::prelude::*;

use crate::components::pagination::{Pagination, PaginationEllipsis, PaginationLink};

/// The browser follows the links. Only the current page has aria-current.
#[component]
pub fn Example() -> Element {
    rsx! {
        Pagination { aria_label: "Search results", id: "result-pages",
            PaginationLink { href: "?page=1", rel: "prev", "Previous" }
            PaginationLink { href: "?page=1", aria_label: "Page 1", "1" }
            PaginationLink { href: "?page=2", aria_label: "Page 2", aria_current: "page", "2" }
            PaginationEllipsis { "…" }
            PaginationLink { href: "?page=8", aria_label: "Page 8", "8" }
            PaginationLink { href: "?page=3", rel: "next", "Next" }
        }
    }
}
