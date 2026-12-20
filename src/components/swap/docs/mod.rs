dioxus_registry_preview::component! {
    group: "actions",
    examples: {
        overview {
            description: "A stable checkbox name with two visual labels.",
        },
        transitions {
            description: "The same icon pair with the default fade, rotation and flip.",
        },
        external {
            description: "The button owns activation and announces its pressed state.",
        },
        controlled {
            description: "The checkbox submits a string only while checked. Lock it to reject changes.",
        },
        states {
            description: "Checked values take precedence over the mixed default. The required checkbox starts mixed.",
        },
        mixed {
            description: "Three views of one selection. Activate a checkbox or choose Select all to resolve the mixed state.",
        },
        field {
            description: "A checkbox bound to a Field, with a separate Commit notification.",
        },
    },
}
