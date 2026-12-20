use dioxus::prelude::*;
use dioxus_field::{
    Binding, ChangeOrigin, FieldControlOptions, FieldMeta, FieldSurface, merge_attributes,
    use_binding, use_field_meta, use_focus_registration,
};
use dioxus_primitives::dioxus_attributes::attributes;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// One native choice. The accessible name is also daisyUI's button text.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterOption {
    value: String,
    label: String,
    disabled: bool,
    class: String,
}

impl FilterOption {
    /// A distinct nonempty submission value and a visible name.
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

    /// Additional button classes for this choice.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }
}

/// A named group of native radios. Supply `aria_label` or `aria_labelledby`.
#[component]
pub fn Filter(
    /// Choices in native keyboard order. A required group needs at least one.
    options: Vec<FilterOption>,
    /// Accessible name of the clear control.
    reset_label: String,
    /// Use a dedicated form and native reset input. Never enable inside another form.
    #[props(default)]
    standalone_form: bool,
    /// Explicit Binding, ahead of Field Context.
    binding: Option<Binding<String>>,
    /// Explicit Field metadata, ahead of Field Context.
    meta: Option<FieldMeta>,
    /// Controlled selection. The empty string means no filter.
    value: Option<ReadSignal<String>>,
    /// Initial standalone selection.
    #[props(default)]
    default_value: String,
    /// Called with the exact option value or the empty string on clearing.
    on_change: Option<EventHandler<String>>,
    /// Called once per user selection or clear.
    on_commit: Option<EventHandler<()>>,
    /// Called when focus leaves the entire group.
    on_focus_exit: Option<EventHandler<()>>,
    /// Form submission name. Defaults to a unique group name.
    name: Option<String>,
    /// Disable the choices and reset control.
    disabled: Option<bool>,
    /// Require a nonempty selection for native submission.
    required: Option<bool>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut values = HashSet::new();
    assert!(
        options
            .iter()
            .all(|item| !item.value.is_empty() && values.insert(&item.value)),
        "Filter values must be unique and nonempty"
    );

    static NEXT_GROUP: AtomicUsize = AtomicUsize::new(0);
    let uid = use_hook(|| NEXT_GROUP.fetch_add(1, Ordering::Relaxed));
    let binding = use_binding(binding, default_value);
    let meta = use_field_meta(meta);
    let selection = value.unwrap_or(binding.read);
    let selected = selection();
    let name = name
        .or_else(|| meta.name().map(|name| name.to_string()))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("filter-{uid}"));
    let meta_attributes = meta.attributes_for(
        &FieldControlOptions::new()
            .disabled(disabled)
            .required(required)
            .surface(FieldSurface::ARIA_WIDGET),
    );
    let disabled = disabled.unwrap_or_else(|| meta.disabled());
    let required = required.unwrap_or_else(|| meta.required());
    assert!(
        !required || !options.is_empty(),
        "A required Filter needs at least one option"
    );
    let base = attributes!(div {
        class: "filter",
        role: "radiogroup"
    });
    let locator = attributes!(div { "data-filter-group": "{uid}" });
    let merged = merge_attributes(vec![meta_attributes, base, attributes, locator]);

    let focus_choice = use_callback(move |clearing: bool| {
        spawn(async move {
            let script = format!(
                r#"
                const group = document.querySelector('[data-filter-group="{uid}"]');
                const active = document.activeElement;
                const item = ({clearing} ? null : group?.querySelector('input:enabled:checked:not(.filter-reset)'))
                    ?? group?.querySelector('input[type=radio]:enabled:not(.filter-reset)');
                // WebKit can focus a surrounding panel on pointer activation.
                // Don't take focus back from a different control.
                if (!{clearing} || active?.contains(group) || group?.contains(active)) item?.focus();
                dioxus.send(item != null);
                "#,
            );
            let _: Result<bool, _> = document::eval(&script).recv().await;
        });
    });
    use_focus_registration(use_callback(move |()| focus_choice.call(false)));

    let change_binding = binding.clone();
    let refresh = dioxus::dioxus_core::schedule_update();
    let choose = use_callback(move |(next, origin): (String, ChangeOrigin)| {
        // The reset disappears on clear. WebKit can drop focus to the body
        // even on arrow selection, since the radio need not be :focus-visible.
        if next.is_empty() && origin == ChangeOrigin::User {
            focus_choice.call(true);
        }
        change_binding.write(next.clone(), origin);
        if let Some(handler) = on_change {
            handler.call(next);
        }
        if origin == ChangeOrigin::User {
            change_binding.commit();
            if let Some(handler) = on_commit {
                handler.call(());
            }
        }
        // Reassert the authoritative value even if a controlled write was refused.
        refresh();
    });
    let exit = use_callback(move |()| {
        binding.focus_exit();
        if let Some(handler) = on_focus_exit {
            handler.call(());
        }
    });
    // As in Rating, an internal focusin cancels the pending Focus Exit.
    let generation = use_hook(|| Rc::new(Cell::new(0_u64)));
    let entering = generation.clone();
    let group = rsx! {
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
            if standalone_form {
                input {
                    type: "reset",
                    class: "btn btn-square",
                    value: "×",
                    aria_label: reset_label,
                    disabled,
                }
            } else if required {
                // A checked empty radio would satisfy HTML required.
                button {
                    type: "button",
                    class: "btn btn-square filter-reset",
                    aria_label: reset_label,
                    disabled,
                    tabindex: 0,
                    onclick: move |_| choose.call((String::new(), ChangeOrigin::User)),
                    "×"
                }
            } else {
                // .btn[aria-label] would replace filter-reset's × with the
                // entire label inside a square. Reference it by id instead.
                input {
                    type: "radio",
                    class: "btn filter-reset",
                    aria_labelledby: "filter-reset-{uid}",
                    name: "{name}",
                    value: "",
                    disabled,
                    onchange: move |_| choose.call((String::new(), ChangeOrigin::User)),
                    ..checked(false),
                }
                span { id: "filter-reset-{uid}", hidden: true, "{reset_label}" }
            }
            for option in options {
                {
                    let choice = option.value;
                    let active = selected == choice;
                    rsx! {
                        input {
                            key: "{choice}",
                            type: "radio",
                            name: "{name}",
                            class: "btn {option.class}",
                            aria_label: option.label,
                            value: "{choice}",
                            disabled: disabled || option.disabled,
                            required,
                            initial_checked: active,
                            onchange: move |_| choose.call((choice.clone(), ChangeOrigin::User)),
                            ..checked(active),
                        }
                    }
                }
            }
        }
    };
    if !standalone_form {
        return group;
    }
    rsx! {
        ResetForm {
            uid,
            selection: ResetSelection(selection),
            on_reset: move |origin| {
                if !disabled && !selection.peek().is_empty() {
                    choose.call((String::new(), origin));
                }
            },
            {group}
        }
    }
}

// A bare ReadSignal prop is retargeted in place by Dioxus, transferring
// subscribers even when the new owner has the same value.
#[derive(Clone, Copy, PartialEq)]
struct ResetSelection(ReadSignal<String>);

// Renders and eval.recv can batch lake -> city -> lake. Subscribe directly
// so the native reset listener can distinguish writes before and after it,
// even in the same task and even while the selected option is absent.
fn use_selection_revision(uid: usize, selection: ReadSignal<String>) -> Arc<AtomicUsize> {
    let (revision, watch) = use_hook(move || {
        let revision = Arc::new(AtomicUsize::new(0));
        let current = revision.clone();
        let watch = dioxus_core::ReactiveContext::new_with_callback(
            move || {
                let next = current.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
                // In a Dioxus handler, web eval runs synchronously up to its
                // first await. Writes outside a scope have no document; the
                // next render publishes the revision in either case.
                if dioxus_core::Runtime::try_current()
                    .and_then(|rt| rt.try_current_scope_id())
                    .is_some()
                {
                    document::eval(&format!(
                        r#"
                        const form = document.querySelector('form[data-filter-form="{uid}"]');
                        if (form) form.dataset.filterRevision = "{next}";
                    "#
                    ));
                }
            },
            dioxus_core::current_scope_id(),
            std::panic::Location::caller(),
        );
        (revision, watch)
    });
    // A render can box the same Signal in a fresh ReadSignal. Check the
    // underlying subscription, not the identity of that temporary box.
    let mut subscribed = false;
    selection
        .subscribers()
        .visit(|ctx| subscribed |= *ctx == watch);
    if !subscribed {
        revision.fetch_add(1, Ordering::Relaxed);
        watch.reset_and_run_in(|| drop(selection.read()));
    }
    revision
}

// Dioxus's default_action_enabled only tracks Dioxus handlers. Keep the
// actual native event until *all* listeners have run, including ancestors.
// The observer and its receiving task live only as long as this dedicated form.
#[component]
fn ResetForm(
    /// The group's local locator.
    uid: usize,
    /// The selection can outlive its option while choices reload.
    selection: ResetSelection,
    /// A completed, uncanceled reset.
    on_reset: Callback<ChangeOrigin>,
    children: Element,
) -> Element {
    let revision = use_selection_revision(uid, selection.0);
    let rendered = revision.load(Ordering::Relaxed);
    let mut observer = use_hook(|| CopyValue::new(None::<document::Eval>));
    use_drop(move || {
        if let Some(channel) = observer.take() {
            let _ = channel.send(());
        }
    });
    rsx! {
        form {
            "data-filter-form": "{uid}",
            "data-filter-revision": "{rendered}",
            onmounted: move |_| {
                let script = format!(r#"
                    const form = document.querySelector('form[data-filter-form="{uid}"]');
                    if (!form) return;
                    const controller = new AbortController();
                    const options = {{ signal: controller.signal, capture: true }};
                    let activation;
                    // A rejected radio proposal need not write the owner's signal.
                    let changes = 0;
                    form.addEventListener('change', () => changes++, options);
                    const reset = form.querySelector('input[type=reset]');
                    reset.addEventListener('click', event => {{
                        activation = event;
                        setTimeout(() => {{ if (activation === event) activation = null; }}, 0);
                    }}, options);
                    form.addEventListener('reset', event => {{
                        // A reset during click dispatch is scripted; the native
                        // default action starts only after dispatch finishes.
                        const user = activation?.eventPhase === Event.NONE && !activation.defaultPrevented;
                        if (user) activation = null;
                        if (reset.disabled) return;
                        const revision = Number(form.dataset.filterRevision);
                        const atReset = changes;
                        setTimeout(() => {{
                            if (form.isConnected && !controller.signal.aborted &&
                                !event.defaultPrevented && changes === atReset) {{
                                dioxus.send([revision, user]);
                            }}
                        }}, 0);
                    }}, options);
                    await dioxus.recv();
                    controller.abort();
                "#);
                let mut channel = document::eval(&script);
                observer.set(Some(channel));
                let revision = revision.clone();
                spawn(async move {
                    while let Ok((at_reset, user)) = channel.recv::<(usize, bool)>().await {
                        if revision.load(Ordering::Relaxed) == at_reset {
                            on_reset.call(if user { ChangeOrigin::User } else { ChangeOrigin::Programmatic });
                        }
                    }
                });
            },
            {children}
        }
    }
}

// Dioxus 0.7's checked is not volatile. In particular a checked reset radio
// hidden by CSS would take the whole group out of Tab order in some engines.
fn checked(value: bool) -> Vec<Attribute> {
    vec![Attribute::new("checked", value, None, true)]
}
