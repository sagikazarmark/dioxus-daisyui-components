use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption, RatingPrecision};

/// Supply both choices of each half pair in reading order.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "precision", class: "flex flex-wrap gap-6",
            for precision in RatingPrecision::ALL.iter().copied() {
                Rating {
                    precision,
                    aria_label: "Precision {precision:?}",
                    default_value: if precision == RatingPrecision::Half { "2.5" } else { "2" },
                    options: match precision {
                        RatingPrecision::Half => {
                            ["0.5", "1", "1.5", "2", "2.5", "3"]
                                .into_iter()
                                .map(|value| RatingOption::new(value, format!("{value} of 3")))
                                .collect::<Vec<_>>()
                        }
                        _ => {
                            (1..=3)
                                .map(|n| RatingOption::new(n.to_string(), format!("{n} of 3")))
                                .collect()
                        }
                    },
                }
            }
        }
    }
}
