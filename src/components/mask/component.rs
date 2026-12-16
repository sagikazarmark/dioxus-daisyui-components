use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The outline cut out of the content.
#[derive(Copy, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MaskShape {
    Squircle,
    Heart,
    HexagonVertical,
    HexagonHorizontal,
    Decagon,
    Pentagon,
    Diamond,
    Circle,
    Star,
    BoldStar,
    TriangleUp,
    TriangleDown,
    TriangleLeft,
    TriangleRight,
}

impl MaskShape {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[
        Self::Squircle,
        Self::Heart,
        Self::HexagonVertical,
        Self::HexagonHorizontal,
        Self::Decagon,
        Self::Pentagon,
        Self::Diamond,
        Self::Circle,
        Self::Star,
        Self::BoldStar,
        Self::TriangleUp,
        Self::TriangleDown,
        Self::TriangleLeft,
        Self::TriangleRight,
    ];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Squircle => "mask-squircle",
            Self::Heart => "mask-heart",
            Self::HexagonVertical => "mask-hexagon",
            Self::HexagonHorizontal => "mask-hexagon-2",
            Self::Decagon => "mask-decagon",
            Self::Pentagon => "mask-pentagon",
            Self::Diamond => "mask-diamond",
            Self::Circle => "mask-circle",
            Self::Star => "mask-star",
            Self::BoldStar => "mask-star-2",
            Self::TriangleUp => "mask-triangle",
            Self::TriangleDown => "mask-triangle-2",
            Self::TriangleLeft => "mask-triangle-3",
            Self::TriangleRight => "mask-triangle-4",
        }
    }
}

/// The whole mask or either half in reading order.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum MaskHalf {
    #[default]
    Full,
    Start,
    End,
}

impl MaskHalf {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Full, Self::Start, Self::End];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Full => "",
            Self::Start => "mask-half-1",
            Self::End => "mask-half-2",
        }
    }
}

/// Apply a mask to the caller's content and background.
#[component]
pub fn Mask(
    /// The outline of the mask.
    shape: MaskShape,
    /// Which portion of the outline to show.
    #[props(default)]
    half: MaskHalf,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let shape = shape.class();
    let half = half.class();
    let base = attributes!(div {
        class: "mask {shape} {half}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
