use gpui::*;
use crate::ui::theme::Theme;

/// Renders an icon using Segoe MDL2 Assets font
pub fn icon(icon_char: &'static str) -> Div {
    div()
        .w(px(18.0))
        .h(px(18.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(14.0))
        .font_family("Segoe MDL2 Assets")
        .child(icon_char)
}

/// Renders a small icon (for context menus, etc.)
pub fn icon_small(icon_char: &'static str) -> Div {
    div()
        .w(px(16.0))
        .h(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .font_family("Segoe MDL2 Assets")
        .child(icon_char)
}

/// Creates a standard toolbar button
pub fn toolbar_button(id: &'static str, icon_char: &'static str, enabled: bool) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(32.0))
        .h(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .cursor_pointer()
        .text_size(px(16.0))
        .opacity(if enabled { 1.0 } else { 0.4 })
        .hover(|s| s.bg(Theme::BG_TERTIARY))
        .child(icon(icon_char))
}

/// Creates a separator for toolbars
pub fn toolbar_separator() -> Div {
    div()
        .text_color(Theme::TEXT_DISABLED)
        .text_size(px(16.0))
        .px(px(4.0))
        .child("|")
}
