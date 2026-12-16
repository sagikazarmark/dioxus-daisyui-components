use dioxus::prelude::*;

use crate::components::rating::{Rating, RatingOption};

/// Select the space before the first star to clear, or change the value externally.
#[component]
pub fn Example() -> Element {
    let mut score = use_signal(|| String::from("2"));
    let mut commits = use_signal(|| 0);
    let mut exits = use_signal(|| 0);

    rsx! {
        div { class: "flex flex-wrap items-center gap-4",
            Rating {
                aria_label: "Review",
                clear_label: "Clear review",
                value: ReadSignal::from(score),
                on_change: move |next| score.set(next),
                on_commit: move |_| commits += 1,
                on_focus_exit: move |_| exits += 1,
                options: (1..=5)
                    .map(|n| RatingOption::new(n.to_string(), format!("{n} of 5")))
                    .collect::<Vec<_>>(),
            }
            button {
                class: "btn btn-sm",
                r#type: "button",
                onclick: move |_| score.set("5".into()),
                "Set maximum"
            }
            output { id: "review-log", "Rating: {score} · commits: {commits} · exits: {exits}" }
        }
    }
}
