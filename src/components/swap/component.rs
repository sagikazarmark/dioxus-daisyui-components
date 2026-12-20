use dioxus::prelude::*;
use dioxus_field::{
    Binding, ChangeOrigin, FieldControlOptions, FieldMeta, FieldSurface, merge_attributes,
    use_binding, use_field_meta, use_focus_registration,
};
use dioxus_primitives::dioxus_attributes::attributes;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The effect used when faces change.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum SwapTransition {
    #[default]
    Default,
    Rotate,
    Flip,
}

impl SwapTransition {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Rotate, Self::Flip];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Rotate => "swap-rotate",
            Self::Flip => "swap-flip",
        }
    }
}

/// A label for one [`SwapInput`] followed by the visual faces.
#[component]
pub fn Swap(
    /// The transition between faces.
    #[props(default)]
    transition: SwapTransition,
    #[props(extends = GlobalAttributes)]
    #[props(extends = label)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let transition = transition.class();
    let base = attributes!(label {
        class: "swap {transition}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        label { ..merged, {children} }
    }
}

/// The native checkbox inside [`Swap`]. Supply a stable accessible name on this part.
#[component]
pub fn SwapInput(
    /// Explicit Binding, ahead of Field Context.
    binding: Option<Binding<bool>>,
    /// Explicit Field metadata, ahead of Field Context.
    meta: Option<FieldMeta>,
    /// Controlled checked state.
    value: Option<ReadSignal<bool>>,
    /// Initial standalone checked state.
    #[props(default)]
    default_value: bool,
    /// Start mixed if unchecked. Activation or a rendered `true` consumes this once.
    #[props(default)]
    default_indeterminate: bool,
    /// Called after the browser changes the checkbox.
    on_change: Option<EventHandler<bool>>,
    /// Called after each change.
    on_commit: Option<EventHandler<()>>,
    /// Called when focus leaves the checkbox.
    on_focus_exit: Option<EventHandler<()>>,
    /// Submission name of the native checkbox.
    name: Option<String>,
    /// String submitted when checked. Defaults to the browser's "on".
    form_value: Option<String>,
    /// Whether the checkbox is disabled.
    disabled: Option<bool>,
    /// Whether native validation requires the checkbox to be checked.
    required: Option<bool>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    static NEXT_INPUT: AtomicUsize = AtomicUsize::new(0);
    let uid = use_hook(|| NEXT_INPUT.fetch_add(1, Ordering::Relaxed));
    let binding = use_binding(binding, default_value);
    let meta = use_field_meta(meta);
    let checked = value.unwrap_or(binding.read)();
    // Unlike native activation, assigning checked doesn't clear indeterminate.
    // Only the mount can set it; an owner update can only clear it.
    let mut mixed_default = use_hook(|| CopyValue::new(default_indeterminate && !checked));
    let clear_mixed = use_callback(move |()| set_indeterminate(uid, false));
    if checked && mixed_default.take() {
        // Capture this render. A parent effect can render false again before
        // a reactive effect reads the latest checked value.
        dioxus_core::queue_effect(move || clear_mixed.call(()));
    }
    let meta_attributes = meta.attributes_for(
        &FieldControlOptions::new()
            .name(name.map(Rc::from))
            .disabled(disabled)
            .required(required)
            .surface(FieldSurface::NATIVE),
    );
    // Reassert checked even after a refused change. Native reset uses
    // defaultChecked (initial_checked), not the live checked property.
    let mut control_attributes = attributes!(input {
        "data-swap-input": "{uid}",
        initial_checked: checked,
    });
    control_attributes.push(Attribute::new("checked", checked, None, true));
    let merged = merge_attributes(vec![meta_attributes, attributes, control_attributes]);
    let mut control: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let focus_control = use_callback(move |()| {
        if let Some(input) = control() {
            spawn(async move {
                let _ = input.set_focus(true).await;
            });
        }
    });
    use_focus_registration(focus_control);
    let change_binding = binding.clone();
    let refresh = dioxus::dioxus_core::schedule_update();
    rsx! {
        input {
            type: "checkbox",
            value: form_value,
            onmounted: move |event| {
                control.set(Some(event.data()));
                if mixed_default() {
                    set_indeterminate(uid, true);
                }
            },
            onchange: move |event| {
                let next = event.checked();
                change_binding.write(next, ChangeOrigin::User);
                if let Some(handler) = on_change {
                    handler.call(next);
                }
                change_binding.commit();
                if let Some(handler) = on_commit {
                    handler.call(());
                }
                refresh();
            },
            onfocusout: move |_| {
                binding.focus_exit();
                if let Some(handler) = on_focus_exit {
                    handler.call(());
                }
            },
            ..merged,
        }
    }
}

// Dioxus 0.7 has no attribute for this DOM-only property.
fn set_indeterminate(uid: usize, mixed: bool) {
    document::eval(&format!(
        r#"
        const input = document.querySelector('[data-swap-input="{uid}"]');
        if (input) input.indeterminate = {mixed} && !input.checked;
        "#,
    ));
}

/// Decorative faces for an external state owner, without a checkbox or label.
#[component]
pub fn SwapDisplay(
    /// Whether to display the on face.
    active: bool,
    /// The transition between faces.
    #[props(default)]
    transition: SwapTransition,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let transition = transition.class();
    let state = if active { "swap-active" } else { "" };
    let base = attributes!(span {
        class: "swap {transition} {state}",
        aria_hidden: "true"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}

/// Visual content for the checked or active state. Keep interactive elements outside.
#[component]
pub fn SwapOn(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "swap-on",
        aria_hidden: "true"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}

/// Visual content for the unchecked or inactive state.
#[component]
pub fn SwapOff(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "swap-off",
        aria_hidden: "true"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}

/// Face orientation while a Flip checkbox is mixed.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum SwapIndeterminateAppearance {
    #[default]
    Default,
    None,
}

impl SwapIndeterminateAppearance {
    /// Every appearance in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::None];

    /// daisyUI 5.8.3 otherwise leaves the mixed face turned away.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "[.swap-flip_input:indeterminate~&]:transform-none",
            Self::None => "",
        }
    }
}

/// Visual content for a native checkbox's indeterminate state.
#[component]
pub fn SwapIndeterminate(
    /// Turn the mixed face forward during Flip, or supply your own transform.
    #[props(default)]
    appearance: SwapIndeterminateAppearance,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let appearance = appearance.class();
    let base = attributes!(span {
        class: "swap-indeterminate {appearance}",
        aria_hidden: "true"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
}
