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
            description: "A disabled checkbox and a mixed checkbox that becomes binary on activation.",
        },
        mixed {
            description: "Each transition starts mixed and becomes binary on activation.",
        },
        field {
            description: "A checkbox bound to a Field, with a separate Commit notification.",
        },
    },
}
