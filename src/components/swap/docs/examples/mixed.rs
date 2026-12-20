use dioxus::prelude::*;
use dioxus_field::Binding;

use crate::components::swap::{
    Swap, SwapIndeterminate, SwapIndeterminateAppearance, SwapInput, SwapOff, SwapOn, SwapTransition,
};

/// Three views of the same selection. Either activation or Select all resolves mixed.
#[component]
pub fn Example() -> Element {
    let mut all = use_signal(|| false);
    let mut locked = use_signal(|| false);
    let mut changes = use_signal(|| 0);
    let mut commits = use_signal(|| 0);
    let mut writes = use_signal(|| 0);
    let mut origin = use_signal(String::new);
    let binding = Binding::new(
        all.into(),
        use_callback(move |(next, source)| {
            writes += 1;
            origin.set(format!("{source:?}"));
            if !locked() {
                all.set(next);
            }
        }),
        use_callback(move |_| commits += 1),
    );
    rsx! {
        form { class: "grid gap-3",
            div { class: "flex gap-8", "data-axis": "mixed-transition",
                for transition in SwapTransition::ALL.iter().copied() {
                    Swap { transition,
                        SwapInput {
                            aria_label: "All items {transition:?}",
                            name: "{transition:?}",
                            form_value: "all",
                            default_indeterminate: true,
                            value: ReadSignal::from(all),
                            binding: binding.clone(),
                            on_change: move |_| changes += 1,
                            "data-locked": "{locked}",
                        }
                        SwapIndeterminate { "Some" }
                        SwapOn { "All" }
                        SwapOff { "None" }
                    }
                }
            }
            div { class: "flex flex-wrap gap-2",
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| all.set(true), "Select all" }
                button { r#type: "button", class: "btn btn-sm", onclick: move |_| all.set(false), "Select none" }
                button {
                    r#type: "button", class: "btn btn-sm", aria_pressed: locked(),
                    onclick: move |_| locked.toggle(),
                    "Lock selection"
                }
            }
        }
        output { "All: {all} · writes: {writes} · changes: {changes} · commits: {commits} · origin: {origin}" }
        div { "data-axis": "mixed", class: "flex gap-8",
            for appearance in SwapIndeterminateAppearance::ALL.iter().copied() {
                Swap { transition: SwapTransition::Flip,
                    SwapInput { aria_label: "Selection {appearance:?}", default_indeterminate: true }
                    SwapIndeterminate {
                        appearance,
                        class: if appearance == SwapIndeterminateAppearance::None { "transform-none" } else { "" },
                        "Partial"
                    }
                    SwapOn { "All" }
                    SwapOff { "None" }
                }
            }
        }
    }
}
