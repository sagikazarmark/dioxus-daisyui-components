use dioxus::prelude::*;

use crate::components::pagination::{Pagination, PaginationButton};

/// The caller selects a page and disables the first and last boundaries.
#[component]
pub fn Example() -> Element {
    let mut current = use_signal(|| 1);

    rsx! {
        Pagination {
            id: "gallery-pages",
            aria_label: "Gallery",
            class: "shadow-sm",
            "data-owner": "caller",
            PaginationButton { disabled: current() == 1, onclick: move |_| current -= 1, "Previous" }
            for page in 1..=3 {
                PaginationButton {
                    aria_label: "Page {page}",
                    aria_current: (current() == page).then_some("page"),
                    onclick: move |_| current.set(page),
                    "{page}"
                }
            }
            PaginationButton { disabled: current() == 3, onclick: move |_| current += 1, "Next" }
        }
    }
}
