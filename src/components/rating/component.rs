use dioxus::prelude::*;
use dioxus_field::{
    Binding, ChangeOrigin, FieldControlOptions, FieldMeta, FieldSurface, merge_attributes,
    use_binding, use_field_meta, use_focus_registration,
};
use dioxus_primitives::dioxus_attributes::attributes;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The height of a rating choice.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum RatingSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl RatingSize {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Xs => "rating-xs",
            Self::Sm => "rating-sm",
            Self::Default => "rating-md",
            Self::Lg => "rating-lg",
            Self::Xl => "rating-xl",
        }
    }
}

/// One radio per shape or two radios sharing a shape.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum RatingPrecision {
    #[default]
    Whole,
    Half,
}

impl RatingPrecision {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Whole, Self::Half];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Whole => "",
            Self::Half => "rating-half",
        }
    }
}

/// The mask painted on each radio.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum RatingShape {
    #[default]
    Star,
    BoldStar,
    Heart,
    Circle,
}

impl RatingShape {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Star, Self::BoldStar, Self::Heart, Self::Circle];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Star => "mask-star",
            Self::BoldStar => "mask-star-2",
            Self::Heart => "mask-heart",
            Self::Circle => "mask-circle",
        }
    }
}

/// One native radio. Use distinct nonempty form values in increasing order.
#[derive(Clone, Debug, PartialEq)]
pub struct RatingOption {
    value: String,
    label: String,
    disabled: bool,
    class: String,
}

impl RatingOption {
    /// The exact form value and accessible name of this choice.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            class: String::new(),
        }
    }

    /// Disable this choice independently of the group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Additional classes for this radio, for example a fill colour.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }
}

/// A native radio group. Name it with `aria_label` or `aria_labelledby`.
#[component]
pub fn Rating(
    /// Choices in visual order. Supply pairs for half ratings.
    options: Vec<RatingOption>,
    /// Size of each shape.
    #[props(default)]
    size: RatingSize,
    /// Shape of each mask.
    #[props(default)]
    shape: RatingShape,
    /// Whether successive choices share a shape.
    #[props(default)]
    precision: RatingPrecision,
    /// Accessible name for an optional first radio that selects the empty string.
    /// Required groups omit this radio so clearing cannot satisfy native validation.
    clear_label: Option<String>,
    /// Explicit Binding, ahead of Field Context.
    binding: Option<Binding<String>>,
    /// Explicit Field metadata, ahead of Field Context.
    meta: Option<FieldMeta>,
    /// Controlled form value, or the empty string for no score.
    value: Option<ReadSignal<String>>,
    /// Initial standalone score.
    #[props(default)]
    default_value: String,
    /// Called with the selected form value on native change.
    on_change: Option<EventHandler<String>>,
    /// Called once after each selection.
    on_commit: Option<EventHandler<()>>,
    /// Called when focus leaves the entire group.
    on_focus_exit: Option<EventHandler<()>>,
    /// Native radio group and submission name. Defaults to a unique name.
    name: Option<String>,
    /// Whether to disable every choice.
    disabled: Option<bool>,
    /// Whether a score must be selected for native form submission.
    required: Option<bool>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    static NEXT_GROUP: AtomicUsize = AtomicUsize::new(0);
    let uid = use_hook(|| NEXT_GROUP.fetch_add(1, Ordering::Relaxed));
    let binding = use_binding(binding, default_value);
    let meta = use_field_meta(meta);
    let selected = value.unwrap_or(binding.read)();
    let name = name
        .or_else(|| meta.name().map(|name| name.to_string()))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("rating-{uid}"));
    let meta_attributes = meta.attributes_for(
        &FieldControlOptions::new()
            .disabled(disabled)
            .required(required)
            .surface(FieldSurface::ARIA_WIDGET),
    );
    let disabled = disabled.unwrap_or_else(|| meta.disabled());
    let required = required.unwrap_or_else(|| meta.required());
    let size = size.class();
    let shape = shape.class();
    let layout = precision.class();
    let base = attributes!(div {
        class: "rating {size} {layout}",
        role: "radiogroup"
    });
    let locator = attributes!(div { "data-rating-group": "{uid}" });
    let merged = merge_attributes(vec![meta_attributes, base, attributes, locator]);

    // Field focus follows the browser's tab stop, not the transparent clear target.
    let focus_group = use_callback(move |()| {
        spawn(async move {
            let script = format!(
                r#"
                const group = document.querySelector('[data-rating-group="{uid}"]');
                const item = group?.querySelector('input:enabled:checked:not(.rating-hidden)')
                    ?? group?.querySelector('input:enabled:not(.rating-hidden)');
                item?.focus();
                dioxus.send(item != null);
                "#,
            );
            let _: Result<bool, _> = document::eval(&script).recv().await;
        });
    });
    use_focus_registration(focus_group);

    let change_binding = binding.clone();
    let refresh = dioxus::dioxus_core::schedule_update();
    let choose = use_callback(move |next: String| {
        change_binding.write(next.clone(), ChangeOrigin::User);
        if let Some(handler) = on_change {
            handler.call(next);
        }
        change_binding.commit();
        if let Some(handler) = on_commit {
            handler.call(());
        }
        // A controlled owner can decline the native change without rendering.
        refresh();
    });
    let exit = use_callback(move |()| {
        binding.focus_exit();
        if let Some(handler) = on_focus_exit {
            handler.call(());
        }
    });
    // As in RadioGroup, the next focusin cancels a pending intra-group exit.
    let generation = use_hook(|| Rc::new(Cell::new(0_u64)));
    let entering = generation.clone();
    rsx! {
        div {
            onfocusin: move |_| entering.set(entering.get().wrapping_add(1)),
            onfocusout: move |_| {
                let generation = generation.clone();
                let ticket = generation.get().wrapping_add(1);
                generation.set(ticket);
                spawn(async move {
                    let mut next = document::eval("setTimeout(() => dioxus.send(true), 0);");
                    let _: Result<bool, _> = next.recv().await;
                    if generation.get() == ticket {
                        exit.call(());
                    }
                });
            },
            ..merged,
            if let Some(label) = clear_label.filter(|_| !required) {
                input {
                    type: "radio",
                    class: "rating-hidden",
                    aria_label: label,
                    name: "{name}",
                    value: "",
                    disabled,
                    onchange: move |_| choose.call(String::new()),
                    ..checked(selected.is_empty()),
                }
            }
            for (index, option) in options.into_iter().enumerate() {
                {
                    let half = match precision {
                        RatingPrecision::Whole => "",
                        RatingPrecision::Half if index % 2 == 0 => "mask-half-1",
                        RatingPrecision::Half => "mask-half-2",
                    };
                    let score = option.value;
                    let active = selected == score;
                    rsx! {
                        input {
                            key: "{score}",
                            type: "radio",
                            name: "{name}",
                            class: "mask {shape} {half} {option.class}",
                            aria_label: option.label,
                            value: "{score}",
                            disabled: disabled || option.disabled,
                            required,
                            onchange: move |_| choose.call(score.clone()),
                            ..checked(active),
                        }
                    }
                }
            }
        }
    }
}

// Dioxus 0.7's ordinary checked is not volatile. Reassert the live property
// on refresh and make native reset restore the same rendered selection.
fn checked(active: bool) -> Vec<Attribute> {
    vec![
        Attribute::new("checked", active, None, true),
        Attribute::new("initial_checked", active, None, false),
    ]
}
