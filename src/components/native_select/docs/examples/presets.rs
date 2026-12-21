use dioxus::prelude::*;

use crate::components::native_select::{NativeSelect, NativeSelectOption};

/// Clear the selection only when the view stops matching a preset. Picking
/// the same preset again then counts as a new choice.
#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| None::<&'static str>);
    let mut view = use_signal(|| "Free");
    let mut changes = use_signal(|| 0_u32);
    let mut commits = use_signal(|| 0_u32);
    let free_view = use_callback(move |()| {
        view.set("Free");
        selected.set(None);
    });

    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2",
            onkeydown: move |event| {
                if event.key() == Key::F2 {
                    free_view.call(());
                }
            },
            NativeSelect {
                aria_label: "View preset",
                placeholder: "View",
                value: ReadSignal::from(selected),
                options: vec![
                    NativeSelectOption::new("Front", "Front"),
                    NativeSelectOption::new("Side", "Side"),
                ],
                on_change: move |next| {
                    selected.set(next);
                    view.set(next.unwrap_or("Free"));
                    changes += 1;
                },
                on_commit: move |()| commits += 1,
            }
            button {
                r#type: "button",
                class: "btn btn-sm",
                onclick: move |_| free_view.call(()),
                "Free view (F2)"
            }
            output { "View: {view} · changes: {changes} · commits: {commits}" }
        }
    }
}
