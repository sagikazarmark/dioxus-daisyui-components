use dioxus::prelude::*;

use crate::components::toggle::{Toggle, ToggleColor};

/// Three toggles that answer to nobody, one of them pressed to start with.
///
/// `default_pressed` seeds the Primitive's state, so the third is pressed on
/// the first render. daisyUI reads the same `aria-pressed` a screen reader does.
///
/// Each is a button: it takes focus and Enter and Space work on it.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            Toggle { color: ToggleColor::Primary, aria_label: "Bold", strong { "B" } }
            Toggle { color: ToggleColor::Primary, aria_label: "Italic", em { "I" } }
            Toggle {
                color: ToggleColor::Primary,
                default_pressed: true,
                aria_label: "Underline",
                u { "U" }
            }
        }
    }
}
