use dioxus::prelude::*;
use dioxus_field::Binding;

use crate::components::filter::{Filter, FilterOption};

/// This Filter owns a dedicated form. Its native reset also clears the controlled selection.
#[component]
pub fn Example() -> Element {
    let original = use_signal(|| "lake".to_owned());
    let alternate = use_signal(|| "lake".to_owned());
    let mut use_alternate = use_signal(|| false);
    let mut selection = if use_alternate() { alternate } else { original };
    let mut commits = use_signal(|| 0);
    let mut locked = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let mut writes = use_signal(|| 0);
    let mut origin = use_signal(String::new);
    let mut changes = use_signal(|| 0);
    let mut exits = use_signal(|| 0);
    let binding = Binding::new(
        selection.into(),
        use_callback(move |(next, source)| {
            writes += 1;
            origin.set(format!("{source:?}"));
            if !locked() {
                selection.set(next);
            }
        }),
        use_callback(move |_| commits += 1),
    );
    rsx! {
        div { class: "grid gap-3",
            Filter {
                standalone_form: true,
                aria_label: "Scene",
                reset_label: "Clear scene",
                name: "scene",
                value: ReadSignal::from(selection),
                binding,
                on_change: move |_| changes += 1,
                on_focus_exit: move |_| exits += 1,
                options: if loading() {
                    vec![]
                } else {
                    vec![FilterOption::new("lake", "Lake"), FilterOption::new("city", "City")]
                },
            }
            output { "Scene: {selection} · commits: {commits}" }
            p { "Writes: {writes} · changes: {changes} · origin: {origin}" }
            span { "Focus exits: {exits}" }
            div { class: "flex flex-wrap gap-2",
                for scene in ["city", "lake"] {
                    button {
                        r#type: "button", class: "btn btn-sm",
                        onclick: move |_| selection.set(scene.into()),
                        "Set {scene}"
                    }
                }
                button {
                    r#type: "button", class: "btn btn-sm", aria_pressed: use_alternate(),
                    onclick: move |_| use_alternate.toggle(),
                    "Alternate scene"
                }
            }
            button {
                r#type: "button", class: "btn btn-sm", aria_pressed: locked(),
                onclick: move |_| locked.toggle(),
                "Lock scene"
            }
            button {
                r#type: "button", class: "btn btn-sm", aria_pressed: loading(),
                onclick: move |_| loading.toggle(),
                "Simulate loading"
            }
        }
    }
}
