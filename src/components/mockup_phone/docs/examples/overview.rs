use dioxus::prelude::*;

use crate::components::mockup_phone::{MockupPhone, MockupPhoneDisplay};

/// A simple welcome screen inside a width-limited container.
#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "w-full max-w-60",
            MockupPhone { id: "welcome",
                MockupPhoneDisplay { class: "grid place-items-center bg-base-200 text-xl",
                    "Welcome"
                }
            }
        }
    }
}
