# Presentational components can respond through CSS

ADR-0023's “no behaviour at all” is too narrow. The boundary is who owns the
interaction. A Presentational component can expose ordinary browser affordances
through markup and daisyUI selectors. It owns no interaction state, focus
management, keyboard handling or synchronisation of ARIA attributes.

For example, Carousel needs a focusable scroll container, not a selected slide.
Diff needs two tab stops and a resizable element, not a value or a drag handler.
Dock follows Pagination: native links and buttons retain their own activation,
and the caller identifies the current destination. None of these relies on a
form control's native state as in ADR-0019. Adding a Primitive solely because
something moves risks changing the very child structure daisyUI selects.

This amends ADR-0023's acceptance guidance too. Where the markup enables an
interaction, exercise it in the browser, including focus order, accessible
names and motion preferences where applicable. A missing interaction that
would require Registry logic still needs a suitable behaviour provider.
