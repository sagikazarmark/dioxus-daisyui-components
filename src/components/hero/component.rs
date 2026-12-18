use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// A shared grid cell for an optional overlay followed by the content.
#[component]
pub fn Hero(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { class: "hero" });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}

/// A decorative layer between the background and the content.
#[component]
pub fn HeroOverlay(#[props(extends = GlobalAttributes)] attributes: Vec<Attribute>) -> Element {
    let base = attributes!(div {
        class: "hero-overlay",
        aria_hidden: "true"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged }
    }
}

/// The foreground flex container in a [`Hero`].
#[component]
pub fn HeroContent(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "hero-content"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
