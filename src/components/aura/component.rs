use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// The border light or glow painted around the content.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum AuraAppearance {
    #[default]
    Default,
    Dual,
    Rainbow,
    Holo,
    Gold,
    Silver,
    Glow,
}

impl AuraAppearance {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::Dual,
        Self::Rainbow,
        Self::Holo,
        Self::Gold,
        Self::Silver,
        Self::Glow,
    ];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Dual => "aura-dual",
            Self::Rainbow => "aura-rainbow",
            Self::Holo => "aura-holo",
            Self::Gold => "aura-gold",
            Self::Silver => "aura-silver",
            Self::Glow => "aura-glow",
        }
    }
}

/// Space for the light around the content.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum AuraSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl AuraSize {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Xs => "aura-xs",
            Self::Sm => "aura-sm",
            Self::Default => "aura-md",
            Self::Lg => "aura-lg",
            Self::Xl => "aura-xl",
        }
    }
}

/// A decorative light. The highlighted control or card must be a direct child.
#[component]
pub fn Aura(
    /// The light pattern to paint.
    #[props(default)]
    appearance: AuraAppearance,
    /// The padding around the content.
    #[props(default)]
    size: AuraSize,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let appearance = appearance.class();
    let size = size.class();
    let base = attributes!(div {
        class: "aura {appearance} {size}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}
