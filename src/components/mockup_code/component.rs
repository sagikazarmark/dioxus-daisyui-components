use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// A decorative terminal containing one or more [`MockupCodeLine`]s.
#[component]
pub fn MockupCode(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "mockup-code"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// A preformatted line. Caller attributes, including highlighting, reach the `pre`.
#[component]
pub fn MockupCodeLine(
    /// Optional prompt, output marker or line number drawn before the code.
    prefix: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(pre { "data-prefix": prefix });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { pre { ..merged, code { {children} } } }
}
