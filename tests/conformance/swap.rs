use dioxus::prelude::*;
use dioxus_daisyui_components::components::{field::Field, swap::SwapInput};
use dioxus_field::{ChangeOrigin, testing::FocusExitOrderProbe};
use dioxus_html::SerializedFocusData;

use crate::harness::*;

fn interaction(harness: InteractionHarness<bool>) -> Element {
    let value = use_signal(|| false);
    let trio = harness.trio(value.into());
    rsx! {
        SwapInput {
            value: trio.value,
            on_change: trio.on_change,
            on_commit: trio.on_commit,
            aria_label: "Sound",
        }
    }
}

#[test]
fn native_change_commits_the_boolean_before_submit() {
    let harness = InteractionHarness::new();
    let dom = InteractionDom::mount(
        VirtualDom::new_with_props(interaction, harness.clone()),
        "change",
    );
    dispatch_input_event(&dom, "change", "true");
    dom.dom.in_runtime(|| harness.submit());
    harness.changes.assert_writes(&[(true, ChangeOrigin::User)]);
    harness.commits.assert_commit_before_submit();
}

#[test]
fn explicit_binding_wins_and_focus_exit_follows_commit() {
    fn app(probe: FocusExitOrderProbe) -> Element {
        let checked = use_signal(|| true);
        let other = use_signal(|| false);
        let binding = probe.binding(checked.into());
        let context = dioxus_field::FieldContext::new(dioxus_field::Binding::<bool>::from(other));
        rsx! { Field { context, SwapInput { binding, aria_label: "Sound" } } }
    }
    let probe = FocusExitOrderProbe::new();
    let dom = InteractionDom::mount(VirtualDom::new_with_props(app, probe.clone()), "change");
    assert!(dom.attributes.has("checked"));
    dispatch_input_event(&dom, "change", "false");
    dom.dispatch("focusout", SerializedFocusData::default());
    probe.assert_write_and_commit_before_focus_exit();
}

#[test]
fn field_focus_requests_target_the_checkbox() {
    assert_focus_request_round_trip(|| rsx! { SwapInput { aria_label: "Sound" } }, mount_control);
}
