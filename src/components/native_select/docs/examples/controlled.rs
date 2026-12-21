use dioxus::prelude::*;

use crate::components::native_select::{NativeSelect, NativeSelectOption};

/// Lock the flavor to decline user picks. The form still submits the owner's value.
#[component]
pub fn Example() -> Element {
    let mut value: Signal<Option<String>> = use_signal(|| Some(String::from("lemon")));
    let mut locked = use_signal(|| false);
    let mut changes = use_signal(|| 0_u32);
    let mut commits = use_signal(|| 0_u32);

    rsx! {
        form { class: "flex flex-wrap items-center gap-2",
            NativeSelect {
                id: "controlled-native-select",
                name: "flavor",
                aria_label: "Controlled flavor",
                placeholder: "Pick a flavor",
                value: ReadSignal::from(value),
                options: vec![
                    NativeSelectOption::new(String::from("orange"), "Orange"),
                    NativeSelectOption::new(String::from("lemon"), "Lemon"),
                    NativeSelectOption::new(String::from("cherry"), "Cherry"),
                ],
                on_change: move |next| {
                    if !locked() {
                        value.set(next);
                    }
                    changes += 1;
                },
                on_commit: move |()| commits += 1,
            }
            button {
                r#type: "button",
                class: "btn btn-sm",
                aria_pressed: locked(),
                onclick: move |_| locked.toggle(),
                "Lock flavor"
            }
            button {
                id: "select-cherry-externally",
                r#type: "button",
                class: "btn btn-sm",
                onclick: move |_| value.set(Some(String::from("cherry"))),
                "Select cherry"
            }
            output { "data-testid": "controlled-native-select-value",
                {format!("{:?}", value())}
            }
            Counts { changes, commits }
        }
    }
}

// Keep the owner idle when a pick is declined.
#[component]
fn Counts(changes: Signal<u32>, commits: Signal<u32>) -> Element {
    rsx! {
        span { "Changes: " output { "data-testid": "native-select-changes", "{changes}" } }
        span { "Commits: " output { "data-testid": "native-select-commits", "{commits}" } }
    }
}
