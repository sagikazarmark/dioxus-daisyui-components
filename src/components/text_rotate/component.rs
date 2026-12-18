use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// An inline rotation. Supply two to six [`TextRotateItem`] children.
#[component]
pub fn TextRotate(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "text-rotate"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, span { {children} } }
    }
}

/// One independently styled entry in the rotating grid.
#[component]
pub fn TextRotateItem(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let merged = merge_attributes(vec![attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}
