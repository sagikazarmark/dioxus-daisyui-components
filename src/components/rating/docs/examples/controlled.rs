use dioxus::prelude::*;

use crate::components::rating::Rating;
use crate::examples::rating::overview::five_scores;

/// Select the space before the first star to clear, or change the value externally.
#[component]
pub fn Example() -> Element {
    let mut score = use_signal(|| String::from("2"));
    let mut locked = use_signal(|| false);
    let mut commits = use_signal(|| 0);
    let mut exits = use_signal(|| 0);

    rsx! {
        form { class: "flex flex-wrap items-center gap-4",
            Rating {
                aria_label: "Review",
                name: "review",
                clear_label: "Clear review",
                value: ReadSignal::from(score),
                on_change: move |next| {
                    if !locked() {
                        score.set(next);
                    }
                },
                on_commit: move |_| commits += 1,
                on_focus_exit: move |_| exits += 1,
                options: five_scores(),
            }
            button {
                class: "btn btn-sm",
                r#type: "button",
                onclick: move |_| score.set("5".into()),
                "Set maximum"
            }
            button {
                class: "btn btn-sm", r#type: "button", aria_pressed: locked(),
                onclick: move |_| locked.toggle(),
                "Lock score"
            }
        }
        output { id: "review-log", "Rating: {score} · commits: {commits} · exits: {exits}" }
    }
}
