use dioxus::prelude::*;

use crate::components::filter::{Filter, FilterOption};

/// Choose a medium or a format independently. Use the cross to show all choices again.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid gap-4",
            Filter {
                id: "medium",
                class: "gap-y-2",
                aria_label: "Medium",
                reset_label: "Clear medium",
                options: vec![
                    FilterOption::new("ink", "Ink").class("btn-outline"),
                    FilterOption::new("oil", "Oil"),
                    FilterOption::new("chalk", "Chalk").disabled(true),
                ],
            }
            Filter {
                aria_label: "Format",
                reset_label: "Clear format",
                default_value: "small",
                options: vec![FilterOption::new("small", "Small"), FilterOption::new("large", "Large")],
            }
        }
    }
}
