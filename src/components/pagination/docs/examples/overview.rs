use dioxus::prelude::*;

use crate::components::pagination::{Pagination, PaginationEllipsis, PaginationLink};

/// The caller supplies real destinations and marks the current chapter.
#[component]
pub fn Example() -> Element {
    // The Preview keeps the theme in its route. In your app, use your own
    // destinations and query parameters, and mark the page you're on.
    let crate::Route::Component { theme, .. } = use_route() else {
        return rsx! {};
    };
    rsx! {
        Pagination { aria_label: "Navigation guide", id: "result-pages",
            PaginationLink { href: "/components/link?theme={theme}", rel: "prev", "Previous" }
            PaginationLink { href: "/components/link?theme={theme}", aria_label: "Page 1: Link", "1" }
            PaginationLink { href: "/components/pagination?theme={theme}", aria_label: "Page 2: Pagination", aria_current: "page", "2" }
            PaginationEllipsis { "…" }
            PaginationLink { href: "/components/dock?theme={theme}", aria_label: "Page 8: Dock", "8" }
            PaginationLink { href: "/components/menu?theme={theme}", rel: "next", "Next" }
        }
    }
}
