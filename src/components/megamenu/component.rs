use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Height, padding and type size of the navigation items.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum MegamenuSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl MegamenuSize {
    /// Every size, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    /// The complete daisyUI class.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Xs => "megamenu-xs",
            Self::Sm => "megamenu-sm",
            Self::Default => "megamenu-md",
            Self::Lg => "megamenu-lg",
            Self::Xl => "megamenu-xl",
        }
    }
}

/// Size panels to their content, the navigation bar or the page.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum MegamenuPanelWidth {
    #[default]
    Default,
    Wide,
    Full,
}

impl MegamenuPanelWidth {
    /// Every panel width, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Wide, Self::Full];

    /// The complete daisyUI modifier.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Wide => "megamenu-wide",
            Self::Full => "megamenu-full",
        }
    }
}

/// A horizontal bar or a vertical popover opened by an external button.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum MegamenuDirection {
    #[default]
    Horizontal,
    Vertical,
}

impl MegamenuDirection {
    /// Every direction, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Horizontal, Self::Vertical];

    /// The complete daisyUI modifier.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Horizontal => "",
            Self::Vertical => "megamenu-vertical",
        }
    }
}

/// One navigation bar per document. Put links, buttons and trigger/panel pairs directly inside.
#[component]
pub fn Megamenu(
    /// Name of the navigation landmark.
    aria_label: String,
    /// Size of items on the bar.
    #[props(default)]
    size: MegamenuSize,
    /// Width of open panels.
    #[props(default)]
    panel_width: MegamenuPanelWidth,
    /// Vertical navigation requires an id and an external popover trigger.
    #[props(default)]
    direction: MegamenuDirection,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let popover = (direction == MegamenuDirection::Vertical).then_some("auto");
    let direction = direction.class();
    let size = size.class();
    let width = panel_width.class();
    let base = attributes!(nav {
        class: "megamenu {direction} {size} {width}",
        aria_label,
        popover,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        nav { ..merged,
            span { class: "megamenu-active", aria_hidden: "true" }
            {children}
        }
    }
}

/// Native popover invoker. Follow immediately with the matching [`MegamenuPanel`].
#[component]
pub fn MegamenuTrigger(
    /// Document-unique id of the adjacent panel.
    target_id: String,
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(button { type: "button", "popovertarget": target_id });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { button { ..merged, {children} } }
}

// Resolve DioxusLabs/dioxus#5271 in favour of the native element (ADR-0034).
#[allow(dead_code)]
impl<F> MegamenuTriggerPropsBuilder<F>
where
    Self: dioxus_elements::extensions::ButtonExtension,
{
    /// The button's `autofocus` attribute.
    pub fn autofocus(self, value: impl dioxus::dioxus_core::IntoAttributeValue) -> Self {
        dioxus_elements::extensions::ButtonExtension::autofocus(self, value)
    }
}

/// Native, light-dismissible panel with arbitrary content.
#[component]
pub fn MegamenuPanel(
    /// The id targeted by the preceding trigger.
    id: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        id,
        popover: "auto"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// An adjacent trigger and panel with a shared id. Attributes reach the panel.
#[component]
pub fn MegamenuItem(
    /// Trigger content, including its accessible name.
    trigger: Element,
    /// Panel id, generated once per mounted item when omitted.
    id: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    static NEXT_ITEM: AtomicUsize = AtomicUsize::new(0);
    let uid = use_hook(|| NEXT_ITEM.fetch_add(1, Ordering::Relaxed));
    let id = id.unwrap_or_else(|| format!("megamenu-panel-{uid}"));
    rsx! {
        MegamenuTrigger { target_id: id.clone(), {trigger} }
        MegamenuPanel { id, attributes, {children} }
    }
}
