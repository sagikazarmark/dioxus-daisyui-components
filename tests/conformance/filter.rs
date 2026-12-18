use dioxus::prelude::*;
use dioxus_daisyui_components::components::{
    field::Field,
    filter::{Filter, FilterOption},
};
use dioxus_field::{ChangeOrigin, testing::ChangeOriginProbe};
use dioxus_html::SerializedMouseData;

use crate::harness::*;

#[test]
fn only_optional_filters_can_render_without_choices() {
    fn empty(required: bool) -> Element {
        rsx! { Filter { required, options: vec![], reset_label: "Clear", aria_label: "Empty" } }
    }

    // Dioxus catches a rejected Component's panic instead of mounting the group.
    for required in [false, true] {
        let edits = VirtualDom::new_with_props(empty, required)
            .rebuild_to_vec()
            .edits;
        let mounted = edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus_core::Mutation::SetAttribute {
                    name: "data-filter-group",
                    ..
                }
            )
        });
        assert_eq!(mounted, !required);
    }
}

#[test]
fn a_bubbling_click_cancellation_preserves_programmatic_reset_origin() {
    fn app(harness: InteractionHarness<String>) -> Element {
        let value = use_signal(|| "lake".to_owned());
        rsx! {
            div { onclick: move |event| event.prevent_default(),
                Filter {
                    standalone_form: true,
                    binding: harness.binding(value.into()),
                    reset_label: "Clear",
                    options: vec![FilterOption::new("lake", "Lake")],
                }
            }
        }
    }

    let harness = InteractionHarness::new();
    let (button, mut dom) = InteractionDom::mount_with_edits(
        VirtualDom::new_with_props(app, harness.clone()),
        "reset",
        |edits| {
            edits.iter().find_map(|edit| match edit {
                dioxus_core::Mutation::NewEventListener { name, id } if name == "click" => {
                    let mut attributes = ControlAttributes::default();
                    attributes.apply(edits, *id);
                    (attributes.get("aria-label") == Some("Clear")).then_some(*id)
                }
                _ => None,
            })
        },
    );
    let form = dom.control;
    dom.control = button.expect("reset input");
    dom.dispatch("click", SerializedMouseData::default());
    // No timer or render between the cancelled activation and form.reset().
    dom.control = form;
    dispatch_input_event(&dom, "reset", "");
    harness
        .changes
        .assert_writes(&[(String::new(), ChangeOrigin::Programmatic)]);
}

fn interaction(harness: InteractionHarness<String>) -> Element {
    let selection = use_signal(String::new);
    let trio = harness.trio(selection.into());
    rsx! {
        Filter {
            reset_label: "Clear",
            standalone_form: true,
            options: vec![FilterOption::new("in-stock", "Available")],
            value: trio.value,
            on_change: trio.on_change,
            on_commit: trio.on_commit,
            aria_label: "Filter",
        }
    }
}

#[test]
fn choice_writes_its_exact_form_value_and_commits_before_submit() {
    let harness = InteractionHarness::new();
    let dom = InteractionDom::mount(
        VirtualDom::new_with_props(interaction, harness.clone()),
        "change",
    );
    dispatch_input_event(&dom, "change", "in-stock");
    dom.dom.in_runtime(|| harness.submit());
    harness
        .changes
        .assert_writes(&[("in-stock".into(), ChangeOrigin::User)]);
    harness.commits.assert_commit_before_submit();
}

fn resolution(harness: ResolutionHarness<String>) -> Element {
    let scaffold = use_resolution_scaffold(&harness, "1".into(), "2".into());
    let context = scaffold.field_context();
    let explicit = matches!(harness.source, ResolutionSource::Explicit);
    rsx! {
        Field { context,
            Filter {
                reset_label: "Clear",
                standalone_form: true,
                options: vec![FilterOption::new("1", "One"), FilterOption::new("2", "Two")],
                binding: explicit.then_some(scaffold.explicit_binding),
                meta: explicit.then_some(scaffold.explicit_meta),
                disabled: false,
                aria_label: "Filter",
            }
        }
    }
}

#[test]
fn explicit_and_context_bindings_agree_with_the_native_radio_metadata() {
    for (source, explicit) in [
        (ResolutionSource::Explicit, true),
        (ResolutionSource::Context, false),
    ] {
        let harness = ResolutionHarness {
            source,
            explicit_changes: ChangeOriginProbe::new(),
            context_changes: ChangeOriginProbe::new(),
        };
        let dom = InteractionDom::mount(
            VirtualDom::new_with_props(resolution, harness.clone()),
            "change",
        );
        assert_eq!(dom.attributes.has("checked"), explicit);
        assert_eq!(
            dom.attributes.get("name"),
            Some(if explicit {
                "explicit-meta-name"
            } else {
                "context-name"
            })
        );
        assert!(dom.attributes.has("required"));
        assert!(!dom.attributes.has("disabled"));
        dispatch_input_event(&dom, "change", "1");
        let (active, other) = if explicit {
            (harness.explicit_changes, harness.context_changes)
        } else {
            (harness.context_changes, harness.explicit_changes)
        };
        active.assert_writes(&[("1".into(), ChangeOrigin::User)]);
        other.assert_writes(&[]);
    }
}
