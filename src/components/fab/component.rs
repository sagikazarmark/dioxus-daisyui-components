use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// Placement of actions around the trigger.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum FabArrangement {
    #[default]
    Vertical,
    Flower,
}

impl FabArrangement {
    /// Every arrangement, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Vertical, Self::Flower];

    /// The complete daisyUI modifier.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Vertical => "",
            Self::Flower => "fab-flower",
        }
    }
}

/// What occupies the trigger's position while the dial has focus.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum FabReplacement {
    /// Non-focusable decoration. Clicking it releases focus.
    Close(Element),
    /// An operable primary action, such as a native button.
    MainAction(Element),
}

/// Keyboard focus on the replacement while the trigger is transparent.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum FabFocusAppearance {
    #[default]
    Default,
    None,
}

impl FabFocusAppearance {
    /// Every appearance in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::None];

    /// Mirror the named peer's keyboard focus on the visible replacement.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => {
                "peer-focus-visible/fab:outline-2 peer-focus-visible/fab:outline-offset-2"
            }
            Self::None => "",
        }
    }
}

/// Put [`FabTrigger`] first, followed by one direct child per action.
#[component]
pub fn Fab(
    /// Stack actions vertically or fan out up to four.
    #[props(default)]
    arrangement: FabArrangement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let arrangement = arrangement.class();
    let base = attributes!(div {
        class: "fab {arrangement}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// A focusable native trigger and its optional, mutually exclusive replacement.
#[component]
pub fn FabTrigger(
    /// Close decoration or main action shown over the trigger on focus.
    replacement: Option<FabReplacement>,
    /// Keyboard focus indicator on the replacement.
    #[props(default)]
    focus_appearance: FabFocusAppearance,
    /// Additional classes on the close or main-action wrapper.
    #[props(default)]
    replacement_class: String,
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    // Explicit tabindex also makes pointer clicks focus the button in WebKit.
    let base =
        attributes!(button { type: "button", tabindex: 0, class: "btn btn-circle peer/fab" });
    let merged = merge_attributes(vec![base, attributes]);
    // daisyUI fades the focused trigger itself. Mirror its keyboard outline
    // on the visible replacement until focus moves to an action.
    let focus = focus_appearance.class();
    rsx! {
        button { ..merged, {children} }
        match replacement {
            Some(FabReplacement::Close(content)) => rsx! {
                div { class: "fab-close {focus} {replacement_class}", aria_hidden: "true", {content} }
            },
            Some(FabReplacement::MainAction(content)) => rsx! {
                div { class: "fab-main-action {focus} {replacement_class}", {content} }
            },
            None => rsx! {},
        }
    }
}

// Resolve DioxusLabs/dioxus#5271 in favour of the native element (ADR-0034).
#[allow(dead_code)]
impl<F> FabTriggerPropsBuilder<F>
where
    Self: dioxus_elements::extensions::ButtonExtension,
{
    /// The button's `autofocus` attribute.
    pub fn autofocus(self, value: impl dioxus::dioxus_core::IntoAttributeValue) -> Self {
        dioxus_elements::extensions::ButtonExtension::autofocus(self, value)
    }
}
