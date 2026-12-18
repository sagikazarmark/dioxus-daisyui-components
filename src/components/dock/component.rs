use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// Height of the dock and sizing of its labels.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum DockSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl DockSize {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Xs => "dock-xs",
            Self::Sm => "dock-sm",
            Self::Default => "dock-md",
            Self::Lg => "dock-lg",
            Self::Xl => "dock-xl",
        }
    }
}

/// Explicit visual emphasis for a dock item.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum DockActive {
    #[default]
    Default,
    Active,
}

impl DockActive {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Active];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Active => "dock-active",
        }
    }
}

/// A named bottom navigation landmark. Put links and buttons directly inside.
#[component]
pub fn Dock(
    /// A distinct name for this navigation landmark.
    aria_label: String,
    /// The height of the bar and size of its labels.
    #[props(default)]
    size: DockSize,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let size = size.class();
    let base = attributes!(nav {
        class: "dock {size}",
        aria_label
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        nav { ..merged, {children} }
    }
}

/// A destination in a [`Dock`]. Name it with a label or an accessible name.
#[component]
pub fn DockLink(
    /// The destination URL.
    href: String,
    /// Visual emphasis only. Prefer `aria_current: "page"` for a current destination.
    #[props(default)]
    active: DockActive,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let active = active.class();
    let base = attributes!(a {
        class: "{active}",
        href
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        a { ..merged, {children} }
    }
}

/// A native, non-submitting action in a [`Dock`].
#[component]
pub fn DockButton(
    /// Visual emphasis only. Prefer `aria_current: "page"` for a current destination.
    #[props(default)]
    active: DockActive,
    /// Called on native button activation.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let active = active.class();
    let base = attributes!(button { class: "{active}", type: "button" });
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
impl<F> DockButtonPropsBuilder<F>
where
    Self: dioxus_elements::extensions::ButtonExtension,
{
    /// The button's `autofocus` attribute.
    pub fn autofocus(self, value: impl dioxus::dioxus_core::IntoAttributeValue) -> Self {
        dioxus_elements::extensions::ButtonExtension::autofocus(self, value)
    }
}

/// The optional visible label inside a dock link or button.
#[component]
pub fn DockLabel(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "dock-label"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}
