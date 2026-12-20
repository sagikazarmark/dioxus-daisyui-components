use dioxus::prelude::*;

use crate::components::toggle::Toggle;

/// Programmatic overrides leave each button's last user choice intact.
#[component]
pub fn Example() -> Element {
    let mut first = use_signal(|| Some(true));
    let mut second = use_signal(|| None::<bool>);
    let mut changes = use_signal(|| 0);
    rsx! {
        div { class: "flex flex-wrap items-center gap-3",
            for (name, mut state) in [("First", first), ("Second", second)] {
                Toggle {
                    pressed: state,
                    on_pressed_change: move |next| {
                        changes += 1;
                        if state().is_some() {
                            state.set(Some(next));
                        }
                    },
                    "{name}"
                }
            }
            for (label, next) in [("Force on", Some(true)), ("Force off", Some(false)), ("Use fallback", None)] {
                button {
                    r#type: "button", class: "btn btn-sm",
                    onclick: move |_| {
                        first.set(next);
                        second.set(next);
                    },
                    "{label}"
                }
            }
            output { "Changes: {changes}" }
        }
    }
}
