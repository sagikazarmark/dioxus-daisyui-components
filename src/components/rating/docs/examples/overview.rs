use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption};

/// Shared by the five-point Examples on this page.
pub fn five_scores() -> Vec<RatingOption> {
    (1..=5)
        .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
        .collect()
}

/// Five native choices with an initial rating.
#[component]
pub fn Example() -> Element {
    rsx! {
        Rating {
            aria_label: "Service",
            default_value: "3",
            options: five_scores(),
        }
    }
}
