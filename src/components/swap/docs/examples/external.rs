use dioxus::prelude::*;

use crate::components::swap::{SwapDisplay, SwapOff, SwapOn, SwapTransition};

/// The button owns activation and announces its pressed state.
#[component]
pub fn Example() -> Element {
    let mut playing = use_signal(|| false);

    rsx! {
        button {
            id: "playback",
            r#type: "button",
            class: "btn",
            aria_pressed: "{playing}",
            onclick: move |_| playing.toggle(),
            "Playback"
            SwapDisplay { active: playing(), transition: SwapTransition::Rotate,
                SwapOn { "Ⅱ" }
                SwapOff { "▶" }
            }
        }
    }
}
