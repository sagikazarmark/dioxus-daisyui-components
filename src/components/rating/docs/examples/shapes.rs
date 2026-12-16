use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption, RatingShape};

/// Change the shape independently of the caller’s fill colour.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { "data-axis": "shape", class: "flex flex-wrap gap-6",
            for shape in RatingShape::ALL.iter().copied() {
                Rating {
                    shape,
                    class: "[&>input]:bg-primary",
                    aria_label: "Shape {shape:?}",
                    default_value: "3",
                    options: (1..=5)
                        .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                        .collect::<Vec<_>>(),
                }
            }
        }
    }
}
