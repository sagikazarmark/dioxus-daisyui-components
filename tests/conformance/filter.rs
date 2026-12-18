use dioxus::prelude::*;
use dioxus_daisyui_components::components::{
    field::Field,
    filter::{Filter, FilterOption},
};
use dioxus_field::{ChangeOrigin, testing::ChangeOriginProbe};

use crate::harness::*;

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
