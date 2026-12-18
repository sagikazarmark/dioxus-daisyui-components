use dioxus::prelude::*;

use crate::components::megamenu::{
    Megamenu, MegamenuDirection, MegamenuItem, MegamenuPanel, MegamenuPanelWidth, MegamenuSize,
    MegamenuTrigger,
};

/// Try the sizes and widths on one bar. On small screens, Menu opens the whole navigation.
#[component]
pub fn Example() -> Element {
    let mut size = use_signal(MegamenuSize::default);
    let mut width = use_signal(MegamenuPanelWidth::default);
    let mut direction = use_signal(MegamenuDirection::default);
    let mut saved = use_signal(|| false);

    rsx! {
        div { class: "grid w-full gap-6",
            div {
                button {
                    class: if direction() == MegamenuDirection::Vertical { "btn" } else { "btn sm:hidden" },
                    r#type: "button",
                    "popovertarget": "shop",
                    "Menu"
                }
                Megamenu {
                    id: "shop",
                    aria_label: "Print shop",
                    popover: "auto",
                    // When the whole nav opens, all panels are already visible.
                    // Skip redundant panel buttons in the keyboard order too.
                    class: "max-sm:megamenu-vertical border border-base-300 p-2 open:[&>[popovertarget]]:hidden",
                    size: size(),
                    panel_width: width(),
                    direction: direction(),
                    MegamenuItem {
                        trigger: rsx! { "Prints" },
                        class: "p-4",
                        strong { "Collections" }
                        ul { class: "menu",
                            li { a { href: "#landscapes", "Landscapes" } }
                            li { a { href: "#portraits", "Portraits" } }
                        }
                    }
                    a { href: "#studio", "Studio" }
                    MegamenuTrigger { target_id: "featured", class: "font-bold", "New" }
                    MegamenuPanel { id: "featured", class: "p-4",
                        a { href: "#sunset", class: "link",
                            img {
                                class: "w-40 rounded-box",
                                src: asset!("/assets/prints/ember.svg"),
                                alt: "Lake at sunset",
                            }
                            "Shop the print"
                        }
                    }
                    button {
                        r#type: "button",
                        aria_pressed: saved(),
                        onclick: move |_| saved.toggle(),
                        if saved() { "Saved" } else { "Save" }
                    }
                }
            }
            div { class: "flex flex-wrap gap-2", "data-axis-triggers": "size",
                for item in MegamenuSize::ALL.iter().copied() {
                    button {
                        class: "btn btn-sm", r#type: "button", aria_pressed: size() == item,
                        onclick: move |_| size.set(item), "Size: {item:?}"
                    }
                }
            }
            div { class: "flex flex-wrap gap-2", "data-axis-triggers": "panel-width",
                for item in MegamenuPanelWidth::ALL.iter().copied() {
                    button {
                        class: "btn btn-sm", r#type: "button", aria_pressed: width() == item,
                        onclick: move |_| width.set(item), "Width: {item:?}"
                    }
                }
            }
            div { class: "flex flex-wrap gap-2", "data-axis-triggers": "direction",
                for item in MegamenuDirection::ALL.iter().copied() {
                    button {
                        class: "btn btn-sm", r#type: "button", aria_pressed: direction() == item,
                        onclick: move |_| direction.set(item), "{item:?}"
                    }
                }
            }
        }
    }
}
