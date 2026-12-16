use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The direction along which controls share borders.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum JoinDirection {
    #[default]
    Horizontal,
    Vertical,
}

impl JoinDirection {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Horizontal, Self::Vertical];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Horizontal => "join-horizontal",
            Self::Vertical => "join-vertical",
        }
    }
}

/// Put this class on the element that draws the border, even inside a wrapper.
pub const JOIN_ITEM: &str = "join-item";

/// Visually join controls without changing their markup or tab order.
#[component]
pub fn Join(
    /// Which adjacent borders to join.
    #[props(default)]
    direction: JoinDirection,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let direction = direction.class();
    let base = attributes!(div {
        class: "join {direction}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
