use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption};

/// Five native choices with an initial rating.
#[component]
pub fn Example() -> Element {
    rsx! {
        Rating {
            aria_label: "Service",
            default_value: "3",
            options: (1..=5)
                .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                .collect::<Vec<_>>(),
        }
    }
}
