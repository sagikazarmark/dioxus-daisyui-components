use dioxus::prelude::*;
use dioxus_daisyui_components::components::{
    field::Field,
    filter::{Filter, FilterOption},
};
use dioxus_field::{ChangeOrigin, FieldContext, FieldMetaValues, use_field_meta_state};

use crate::harness::*;

#[test]
fn an_explicit_optional_override_allows_registration_in_a_required_field() {
    fn app((context, required): (FieldContext, Option<bool>)) -> Element {
        let meta = use_field_meta_state(FieldMetaValues {
            required: true,
            ..Default::default()
        });
        rsx! {
            Field { context: context.with_meta(meta),
                Filter { required, options: vec![], reset_label: "Clear", aria_label: "Size" }
            }
        }
    }

    // A required Field without any native validation target is a producer
    // error. Dioxus catches it before the control can register with the Field.
    for required in [None, Some(false)] {
        let context = FieldContext::empty();
        let focus = context.focus_request();
        let mut dom = VirtualDom::new_with_props(app, (context, required));
        dom.rebuild_in_place();
        assert_eq!(dom.in_runtime(|| focus.request()), required == Some(false));
    }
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
    assert_native_radio_resolution(resolution);
}
