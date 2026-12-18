use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// How to arrange the footer columns.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum FooterDirection {
    #[default]
    Vertical,
    Horizontal,
}

impl FooterDirection {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Vertical, Self::Horizontal];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Vertical => "footer-vertical",
            Self::Horizontal => "footer-horizontal",
        }
    }
}

/// Alignment of the columns and their contents.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum FooterPlacement {
    #[default]
    Default,
    Center,
}

impl FooterPlacement {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Center];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Center => "footer-center",
        }
    }
}

/// A page or section footer. Each direct child forms a column.
#[component]
pub fn Footer(
    /// The direction of the column grid.
    #[props(default)]
    direction: FooterDirection,
    /// Where to align the content within the grid.
    #[props(default)]
    placement: FooterPlacement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let direction = direction.class();
    let placement = placement.class();
    let base = attributes!(footer {
        class: "footer {direction} {placement}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        footer { ..merged, {children} }
    }
}

/// A column title. Supply a heading matching the surrounding outline.
#[component]
pub fn FooterTitle(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "footer-title"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
