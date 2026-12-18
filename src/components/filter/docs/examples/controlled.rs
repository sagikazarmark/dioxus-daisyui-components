use dioxus::prelude::*;

use crate::components::filter::{Filter, FilterOption};

/// Selection and clearing commit once. An external update changes only the value.
#[component]
pub fn Example() -> Element {
    let mut selection = use_signal(String::new);
    let mut commits = use_signal(|| 0);
    let mut exits = use_signal(|| 0);
    rsx! {
        div { class: "grid gap-3",
            Filter {
                aria_label: "Edition",
                reset_label: "Clear edition",
                options: vec![FilterOption::new("open", "Open"), FilterOption::new("limited", "Limited")],
                value: ReadSignal::from(selection),
                on_change: move |next| selection.set(next),
                on_commit: move |_| commits += 1,
                on_focus_exit: move |_| exits += 1,
            }
            button {
                r#type: "button", class: "btn",
                onclick: move |_| selection.set("limited".into()),
                "Set limited"
            }
            output { "Edition: {selection} · commits: {commits} · exits: {exits}" }
        }
    }
}
