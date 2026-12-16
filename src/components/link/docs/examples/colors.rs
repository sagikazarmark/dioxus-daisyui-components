use dioxus::prelude::*;

use crate::components::link::{Link as DaisyLink, LinkColor};

/// Theme colours against contrasting backgrounds.
#[component]
pub fn Example() -> Element {
    rsx! {
        div {
            id: "colors",
            "data-axis": "color",
            class: "flex flex-wrap gap-2 text-xl font-bold",
            for color in LinkColor::ALL.iter().copied() {
                DaisyLink {
                    color,
                    href: "#colors",
                    class: match color {
                        LinkColor::Neutral => "bg-neutral-content p-2",
                        LinkColor::Primary => "bg-primary-content p-2",
                        LinkColor::Secondary => "bg-black p-2",
                        LinkColor::Accent => "bg-accent-content p-2",
                        LinkColor::Info => "bg-info-content p-2",
                        LinkColor::Success => "bg-success-content p-2",
                        LinkColor::Warning => "bg-warning-content p-2",
                        LinkColor::Error => "bg-error-content p-2",
                        _ => "bg-base-100 p-2",
                    },
                    "{color:?}"
                }
            }
        }
    }
}
