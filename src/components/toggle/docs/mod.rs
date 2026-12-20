dioxus_registry_preview::component! {
    group: "actions",
    examples: {
        overview {
            description: "Three buttons that stay pressed, one of them pressed to start with.",
        },
        colors {
            description: "Every value of the colour axis, rendered pressed, which is the state daisyUI darkens.",
        },
        sizes {
            description: "Every value of the size axis, smallest first.",
        },
        states {
            description: "Pressed and released buttons, both enabled and disabled.",
        },
        controlled {
            description: "A controlled toggle that the caller can release from another button.",
        },
        ownership {
            description: "Compare releasing an initially controlled toggle with taking control of a standalone one.",
        },
        customization {
            title: "Your own classes",
            description: "A caller's classes join the component's own, and the icon toggle daisyUI's swap is left to the caller for.",
        },
    },
}
