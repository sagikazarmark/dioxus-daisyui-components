use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The scrolling axis.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum CarouselDirection {
    #[default]
    Horizontal,
    Vertical,
}

impl CarouselDirection {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Horizontal, Self::Vertical];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Horizontal => "carousel-horizontal",
            Self::Vertical => "carousel-vertical",
        }
    }
}

/// Alignment of each item in the scrollport.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum CarouselSnap {
    #[default]
    Start,
    Center,
    End,
}

impl CarouselSnap {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Start, Self::Center, Self::End];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Start => "carousel-start",
            Self::Center => "carousel-center",
            Self::End => "carousel-end",
        }
    }
}

/// A focusable scroll group. Give it an accessible name and constrain its size.
#[component]
pub fn Carousel(
    /// Which way to scroll.
    #[props(default)]
    direction: CarouselDirection,
    /// Where items snap in the scrollport.
    #[props(default)]
    snap: CarouselSnap,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let direction = direction.class();
    let snap = snap.class();
    let base = attributes!(div {
        class: "carousel {direction} {snap}",
        role: "group",
        tabindex: "0"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}

/// A direct flex item in a [`Carousel`]. An id makes it a fragment target.
#[component]
pub fn CarouselItem(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "carousel-item"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
