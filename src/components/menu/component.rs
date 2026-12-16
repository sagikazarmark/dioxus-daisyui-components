use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;

/// Layout of the top-level list.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum MenuDirection {
    #[default]
    Vertical,
    Horizontal,
}

impl MenuDirection {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Vertical, Self::Horizontal];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Vertical => "menu-vertical",
            Self::Horizontal => "menu-horizontal",
        }
    }
}

/// The size of menu entries.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum MenuSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl MenuSize {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Xs => "menu-xs",
            Self::Sm => "menu-sm",
            Self::Default => "menu-md",
            Self::Lg => "menu-lg",
            Self::Xl => "menu-xl",
        }
    }
}

/// How an open disclosure presents its submenu.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum MenuLayout {
    #[default]
    Default,
    Paged,
}

impl MenuLayout {
    /// Every value of this axis, in Preview order.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Paged];

    /// The complete daisyUI class for Tailwind to discover.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Paged => "menu-paged",
        }
    }
}

/// An ordinary navigation list. Supply a surrounding `nav` when a landmark is needed.
#[component]
pub fn Menu(
    /// Orientation of the top level.
    #[props(default)]
    direction: MenuDirection,
    /// Size of the entries at every level.
    #[props(default)]
    size: MenuSize,
    /// Whether a disclosure opens a page within the menu.
    #[props(default)]
    layout: MenuLayout,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let direction = direction.class();
    let size = size.class();
    let layout = layout.class();
    let base = attributes!(ul {
        class: "menu {direction} {size} {layout}"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        ul { ..merged, {children} }
    }
}

/// A direct list child. Put the link, button or `details` directly inside.
#[component]
pub fn MenuItem(
    #[props(extends = GlobalAttributes)]
    #[props(extends = li)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let merged = merge_attributes(vec![attributes]);
    rsx! {
        li { ..merged, {children} }
    }
}

/// A noninteractive section title in a [`Menu`] or [`MenuSubmenu`].
#[component]
pub fn MenuTitle(
    #[props(extends = GlobalAttributes)]
    #[props(extends = li)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(li {
        class: "menu-title"
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! {
        li { ..merged, {children} }
    }
}

/// A nested list, directly in a [`MenuItem`] or after a native `summary` in `details`.
#[component]
pub fn MenuSubmenu(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let merged = merge_attributes(vec![attributes]);
    rsx! {
        ul { ..merged, {children} }
    }
}
