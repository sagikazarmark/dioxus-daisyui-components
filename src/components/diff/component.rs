use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// Native resize gutter on the invisible handle.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum DiffResizerAppearance {
    #[default]
    Default,
    None,
}

impl DiffResizerAppearance {
    /// Every appearance in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::None];

    /// Linux WebKit derives the resize corner from a scrollbar. Inherited
    /// scrollbar-color suppresses WebKit sizing, so reset it on the handle.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => {
                "hover:overflow-y-scroll [scrollbar-color:auto] [&::-webkit-scrollbar]:w-3"
            }
            Self::None => "",
        }
    }
}

/// A comparison figure. Supply a name, dimensions, [`DiffBefore`] then [`DiffAfter`].
#[component]
pub fn Diff(
    /// Keep the native resize corner usable in Linux WebKit, or supply your own gutter.
    #[props(default)]
    resizer_appearance: DiffResizerAppearance,
    /// Additional classes on the internal resize handle.
    #[props(default)]
    resizer_class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(figure {
        class: "diff",
        tabindex: "0"
    });
    let merged = merge_attributes(vec![base, attributes]);
    let gutter = resizer_appearance.class();
    rsx! {
        figure { ..merged,
            {children}
            div {
                class: "diff-resizer {gutter} {resizer_class}",
                aria_hidden: "true",
            }
        }
    }
}

/// The clipped first layer. Keyboard focus here reveals the second layer.
#[component]
pub fn DiffBefore(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "diff-item-1",
        tabindex: "0",
        role: "group"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}

/// The full-width second layer beneath [`DiffBefore`].
#[component]
pub fn DiffAfter(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "diff-item-2"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
