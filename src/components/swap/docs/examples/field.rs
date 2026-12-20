use dioxus::prelude::*;
use dioxus_field::{Binding, FieldContext, FieldMetaValues, use_field_meta_state};

use crate::components::field::{Field, FieldLabel};
use crate::components::swap::{Swap, SwapIndeterminate, SwapInput, SwapOff, SwapOn};

/// A checkbox bound to a Field, with a separate Commit notification.
#[component]
pub fn Example() -> Element {
    let mut sound = use_signal(|| false);
    let binding: Binding<bool> = sound.into();
    let meta = use_field_meta_state(FieldMetaValues::default());
    let context = use_hook(move || FieldContext::new(binding).with_meta(meta));
    let mut commits = use_signal(|| 0);
    let mut exits = use_signal(|| 0);
    let mut muted = use_signal(|| false);
    use_effect(move || {
        if muted() && sound() {
            sound.set(false);
        }
    });

    rsx! {
        form {
            Field { context,
                FieldLabel { "Sound" }
                Swap { class: "text-xl justify-self-start",
                    SwapInput {
                        aria_label: "Sound",
                        name: "sound",
                        default_indeterminate: true,
                        on_commit: move |_| commits += 1,
                        on_focus_exit: move |_| exits += 1,
                    }
                    SwapIndeterminate { "Some audible" }
                    SwapOn { "Audible" }
                    SwapOff { "Muted" }
                }
            }
            button { r#type: "button", class: "btn btn-sm", onclick: move |_| sound.toggle(), "Toggle sound" }
            button {
                r#type: "button", class: "btn btn-sm", aria_pressed: muted(),
                onclick: move |_| muted.toggle(),
                "Keep muted"
            }
        }
        output { "Sound: {sound} · commits: {commits} · exits: {exits}" }
    }
}
