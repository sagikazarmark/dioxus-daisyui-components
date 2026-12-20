use dioxus::prelude::*;
use dioxus_field::{Binding, FieldContext};

use crate::components::field::Field;
use crate::components::filter::{Filter, FilterOption};

/// Apply saved choices together, but clear each dedicated form independently.
#[component]
pub fn Example() -> Element {
    let mut size = use_signal(|| "small".to_owned());
    let mut paper = use_signal(|| "plain".to_owned());
    let mut show_paper = use_signal(|| true);
    let context = use_hook(move || FieldContext::from(paper));
    rsx! {
        div { class: "grid gap-3",
            Filter {
                standalone_form: true,
                binding: Binding::from(size),
                name: "size",
                aria_label: "Print format",
                reset_label: "Clear format preset",
                options: vec![FilterOption::new("small", "Small"), FilterOption::new("large", "Large")],
            }
            if show_paper() {
                Field { context,
                    Filter {
                        standalone_form: true,
                        name: "paper",
                        aria_label: "Paper",
                        reset_label: "Clear paper",
                        options: vec![FilterOption::new("plain", "Plain"), FilterOption::new("glossy", "Glossy")],
                    }
                }
            }
            div { class: "flex flex-wrap gap-2",
                for (preset, format, finish) in [("Proof", "small", "plain"), ("Poster", "large", "glossy")] {
                    button {
                        r#type: "button", class: "btn btn-sm",
                        onclick: move |_| {
                            size.set(format.into());
                            paper.set(finish.into());
                        },
                        "{preset}"
                    }
                }
                button {
                    r#type: "button", class: "btn btn-sm", aria_pressed: show_paper(),
                    onclick: move |_| show_paper.toggle(),
                    "Show paper"
                }
            }
            output { "Format: {size} · paper: {paper}" }
        }
    }
}
