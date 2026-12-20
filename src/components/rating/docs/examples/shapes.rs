use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingShape};
use crate::examples::rating::overview::five_scores;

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
                    options: five_scores(),
                }
            }
        }
    }
}
