use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The exposed edge of the layers behind the front item.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum StackPlacement {
    #[default]
    Bottom,
    Top,
    Start,
    End,
}

impl StackPlacement {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Bottom, Self::Top, Self::Start, Self::End];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Bottom => "stack-bottom",
            Self::Top => "stack-top",
            Self::Start => "stack-start",
            Self::End => "stack-end",
        }
    }
}

/// Overlapping direct children, front to back. Layers after the second share a cell.
#[component]
pub fn Stack(
    /// Which edge reveals the underlying layers.
    #[props(default)]
    placement: StackPlacement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let placement = placement.class();
    let base = attributes!(div {
        class: "stack {placement}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
