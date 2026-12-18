use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// A comparison figure. Supply a name, dimensions, [`DiffBefore`] then [`DiffAfter`].
#[component]
pub fn Diff(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(figure {
        class: "diff",
        tabindex: "0"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        figure { ..merged,
            {children}
            // Linux WebKit derives the native resize corner from a scrollbar.
            // Give the invisible handle a gutter on hover, as wide as its
            // clipped hit area. Inherited scrollbar-color suppresses WebKit sizing.
            div {
                class: "diff-resizer hover:overflow-y-scroll [scrollbar-color:auto] [&::-webkit-scrollbar]:w-3",
                aria_hidden: "true",
            }
        }
    }
}

/// The clipped first layer. Keyboard focus here reveals the second layer.
#[component]
pub fn DiffBefore(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "diff-item-1",
        tabindex: "0",
        role: "group"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}

/// The full-width second layer beneath [`DiffBefore`].
#[component]
pub fn DiffAfter(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "diff-item-2"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
