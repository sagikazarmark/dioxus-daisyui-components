use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// A phone frame. Supply one [`MockupPhoneDisplay`] after the built-in camera.
#[component]
pub fn MockupPhone(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "mockup-phone"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,
            div { class: "mockup-phone-camera", aria_hidden: "true" }
            {children}
        }
    }
}

/// A clipped content surface. A direct image fills the display.
#[component]
pub fn MockupPhoneDisplay(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "mockup-phone-display"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}
