use dioxus::prelude::*;

use crate::components::filter::{Filter, FilterOption};

/// This Filter owns a dedicated form. Its native reset also clears the controlled selection.
#[component]
pub fn Example() -> Element {
    let mut selection = use_signal(|| "lake".to_owned());
    let mut commits = use_signal(|| 0);
    rsx! {
        div { class: "grid gap-3",
            Filter {
                standalone_form: true,
                aria_label: "Scene",
                reset_label: "Clear scene",
                name: "scene",
                value: ReadSignal::from(selection),
                on_change: move |next| selection.set(next),
                on_commit: move |_| commits += 1,
                options: vec![FilterOption::new("lake", "Lake"), FilterOption::new("city", "City")],
            }
            output { "Scene: {selection} · commits: {commits}" }
        }
    }
}
