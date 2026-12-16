use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The colour of a link. Default inherits the surrounding text colour.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum LinkColor {
    #[default]
    Default,
    Neutral,
    Primary,
    Secondary,
    Accent,
    Info,
    Success,
    Warning,
    Error,
}

impl LinkColor {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::Neutral,
        Self::Primary,
        Self::Secondary,
        Self::Accent,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Error,
    ];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Neutral => "link-neutral",
            Self::Primary => "link-primary",
            Self::Secondary => "link-secondary",
            Self::Accent => "link-accent",
            Self::Info => "link-info",
            Self::Success => "link-success",
            Self::Warning => "link-warning",
            Self::Error => "link-error",
        }
    }
}

/// When to underline a link.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum LinkUnderline {
    #[default]
    Always,
    Hover,
}

impl LinkUnderline {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Always, Self::Hover];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Always => "",
            Self::Hover => "link-hover",
        }
    }
}

/// A native anchor. Import as `DaisyLink` alongside Dioxus's router `Link`.
#[component]
pub fn Link(
    /// The anchor's destination, resolved by the browser.
    href: String,
    /// daisyUI's link colour.
    #[props(default)]
    color: LinkColor,
    /// When to show the underline.
    #[props(default)]
    underline: LinkUnderline,
    /// Called on activation with the native click event.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let color = color.class();
    let underline = underline.class();
    let base = attributes!(a {
        class: "link {color} {underline}",
        href
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        a {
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
