use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// Supply one noninteractive element. Put a link around the entire wrapper.
#[component]
pub fn Hover3D(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { class: "hover-3d" });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged,
            {children}
            for _ in 0..8 {
                div {}
            }
        }
    }
}
