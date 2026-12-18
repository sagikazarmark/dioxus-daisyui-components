use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// A figure containing up to ten direct image children, default image first.
#[component]
pub fn HoverGallery(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(figure {
        class: "hover-gallery"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        figure { ..merged, {children} }
    }
}
