use std::collections::HashSet;

use dioxus::prelude::*;

use crate::components::toggle_group::{ToggleGroup, ToggleItem};

/// The single selection starts controlled; the multiple selection starts standalone.
#[component]
pub fn Example() -> Element {
    let mut single = use_signal(|| Some(HashSet::from([0usize])));
    let mut multiple = use_signal(|| None::<HashSet<usize>>);
    let mut changes = use_signal(|| 0);
    rsx! {
        div { class: "grid gap-3",
            for (allow_multiple_pressed, mut state) in [(false, single), (true, multiple)] {
                ToggleGroup {
                    horizontal: true,
                    allow_multiple_pressed,
                    pressed: state,
                    default_pressed: HashSet::from([1usize]),
                    on_pressed_change: move |next| {
                        changes += 1;
                        if state().is_some() {
                            state.set(Some(next));
                        }
                    },
                    ToggleItem { index: 0usize, "First" }
                    ToggleItem { index: 1usize, "Second" }
                }
            }
            div { class: "flex gap-2",
                for (label, index) in [("Force first", Some(0)), ("Force second", Some(1)), ("Use fallback", None)] {
                    button {
                        r#type: "button", class: "btn btn-sm",
                        onclick: move |_| {
                            let next = index.map(|i| HashSet::from([i]));
                            single.set(next.clone());
                            multiple.set(next);
                        },
                        "{label}"
                    }
                }
            }
            output { "Changes: {changes}" }
        }
    }
}
