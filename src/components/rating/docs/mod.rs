dioxus_registry_preview::component! {
    group: "data-input",
    examples: {
        overview {
            description: "Five native choices with an initial rating. See the code for the shared five_scores fixture.",
        },
        sizes {
            description: "Five independently named groups, from extra small to extra large.",
        },
        shapes {
            description: "Change the shape independently of the caller’s fill colour.",
        },
        precision {
            description: "Supply both choices of each half pair in reading order.",
        },
        controlled {
            description: "Select the space before the first star to clear. Lock the score to reject changes.",
        },
        form {
            description: "Only the required group submits. The previous score is disabled.",
        },
        field {
            description: "Field supplies the name, required state, description and focus target.",
        },
    },
}
