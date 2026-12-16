use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The orientation of the joined controls.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum PaginationDirection {
    #[default]
    Horizontal,
    Vertical,
}

impl PaginationDirection {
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

/// The button size of a page or gap.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum PaginationSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl PaginationSize {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Xs => "btn-xs",
            Self::Sm => "btn-sm",
            Self::Default => "btn-md",
            Self::Lg => "btn-lg",
            Self::Xl => "btn-xl",
        }
    }
}

/// A named navigation landmark. The caller chooses the pages and marks the current one.
#[component]
pub fn Pagination(
    /// A distinct accessible name for this set of pages.
    aria_label: String,
    /// Which adjacent borders to join.
    #[props(default)]
    direction: PaginationDirection,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let direction = direction.class();
    let base = attributes!(nav {
        class: "join {direction}",
        aria_label
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        nav { ..merged, {children} }
    }
}

/// A page with a URL. Use `aria_current: "page"` on the current destination.
#[component]
pub fn PaginationLink(
    /// The page's URL.
    href: String,
    /// daisyUI button size.
    #[props(default)]
    size: PaginationSize,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let size = size.class();
    let base = attributes!(a {
        class: "join-item btn {size}",
        href
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        a { ..merged, {children} }
    }
}

/// A page action or a disabled boundary. Defaults to a non-submitting button.
#[component]
pub fn PaginationButton(
    /// daisyUI button size.
    #[props(default)]
    size: PaginationSize,
    /// Called when the page action is activated.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let size = size.class();
    let base = attributes!(button { class: "join-item btn {size}", type: "button" });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        button {
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            ..merged,
            {children}
        }
    }
}

// Resolve DioxusLabs/dioxus#5271 in favour of the native element (ADR-0034).
#[allow(dead_code)]
impl<F> PaginationButtonPropsBuilder<F>
where
    Self: dioxus_elements::extensions::ButtonExtension,
{
    /// The button's `autofocus` attribute.
    pub fn autofocus(self, value: impl dioxus::dioxus_core::IntoAttributeValue) -> Self {
        dioxus_elements::extensions::ButtonExtension::autofocus(self, value)
    }
}

/// A noninteractive gap. Supply an ellipsis or other localized separator as content.
#[component]
pub fn PaginationEllipsis(
    /// daisyUI button size.
    #[props(default)]
    size: PaginationSize,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let size = size.class();
    let base = attributes!(span {
        class: "join-item btn btn-disabled {size}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}
