use dioxus::prelude::*;

use crate::components::filter::{Filter, FilterOption};

/// An optional filter need not contribute a form entry while its options load.
#[component]
pub fn Example() -> Element {
    let mut options = use_signal(Vec::new);
    rsx! {
        form { class: "grid gap-3",
            Filter {
                aria_label: "Print size",
                reset_label: "Clear size",
                name: "size",
                options: options(),
            }
            button {
                r#type: "button", class: "btn",
                onclick: move |_| options.set(vec![FilterOption::new("a4", "A4"), FilterOption::new("a3", "A3")]),
                "Load sizes"
            }
        }
    }
}
