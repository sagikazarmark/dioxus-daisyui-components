dioxus_registry_preview::component! {
    group: "data-input",
    examples: {
        overview {
            description: "Choose a medium or a format independently. Use the cross to show all choices again.",
        },
        controlled {
            description: "Selection and clearing commit once. An external update changes only the value.",
        },
        field {
            description: "The Field supplies the Binding, form name, description and focus request.",
        },
        form {
            description: "Clearing a choice leaves the search query alone. Disabled choices do not submit.",
        },
        reset {
            description: "This Filter owns a dedicated form. Its native reset also clears the controlled selection.",
        },
        presets {
            description: "Apply saved choices together, but clear each dedicated form independently.",
        },
        empty {
            description: "An optional group can start empty while waiting for choices.",
        },
    },
}
