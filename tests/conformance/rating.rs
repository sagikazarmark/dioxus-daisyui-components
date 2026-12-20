use dioxus::prelude::*;
use dioxus_daisyui_components::components::{
    field::Field,
    rating::{Rating, RatingOption},
};
use dioxus_field::ChangeOrigin;

use crate::harness::*;

fn interaction(harness: InteractionHarness<String>) -> Element {
    let score = use_signal(String::new);
    let trio = harness.trio(score.into());
    rsx! {
        Rating {
            options: vec![RatingOption::new("0.5", "Half")],
            value: trio.value,
            on_change: trio.on_change,
            on_commit: trio.on_commit,
            aria_label: "Rating",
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
    dispatch_input_event(&dom, "change", "0.5");
    dom.dom.in_runtime(|| harness.submit());
    harness
        .changes
        .assert_writes(&[("0.5".into(), ChangeOrigin::User)]);
    harness.commits.assert_commit_before_submit();
}

fn resolution(harness: ResolutionHarness<String>) -> Element {
    let scaffold = use_resolution_scaffold(&harness, "1".into(), "2".into());
    let context = scaffold.field_context();
    let explicit = matches!(harness.source, ResolutionSource::Explicit);
    rsx! {
        Field { context,
            Rating {
                options: vec![RatingOption::new("1", "One"), RatingOption::new("2", "Two")],
                binding: explicit.then_some(scaffold.explicit_binding),
                meta: explicit.then_some(scaffold.explicit_meta),
                disabled: false,
                aria_label: "Rating",
            }
        }
    }
}

#[test]
fn explicit_and_context_bindings_agree_with_the_native_radio_metadata() {
    assert_native_radio_resolution(resolution);
}
