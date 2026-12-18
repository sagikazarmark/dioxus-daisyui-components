use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// Opt a native control or its styled container into daisyUI constraint styling.
pub const VALIDATOR: &str = "validator";

/// Whether an invisible hint still takes up space.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum ValidatorHintLayout {
    #[default]
    Reserve,
    Collapse,
}

impl ValidatorHintLayout {
    /// Every layout, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Reserve, Self::Collapse];

    /// The optional utility daisyUI reverts when the hint becomes visible.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Reserve => "",
            Self::Collapse => "hidden",
        }
    }
}

/// Place after the control carrying [`VALIDATOR`], in a group of its own.
#[component]
pub fn ValidatorHint(
    /// Whether to reserve space before the hint appears.
    #[props(default)]
    layout: ValidatorHintLayout,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let layout = layout.class();
    let base = attributes!(div {
        class: "validator-hint {layout}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}
