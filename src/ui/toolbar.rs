use gpui::*;
use gpui::prelude::FluentBuilder;
use std::path::PathBuf;

use crate::app::{FileManager, ViewMode};
use crate::ui::theme::Theme;
use crate::ui::components::icon;

impl FileManager {
    /// Renders the custom titlebar with window controls
    pub fn render_titlebar(&self, sidebar_collapsed: bool, entity_toggle: Entity<Self>, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("titlebar")
            .w_full()
            .h(px(32.0))
            .bg(Theme::BG_SECONDARY)
            .border_b_1()
            .border_color(Theme::BORDER)
            .flex()
            .items_center()
            .justify_between()
            // Left side - expand button (when collapsed) + draggable area
            .child(
                div()
                    .id("titlebar-left")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .px(px(12.0))
                    .gap(px(8.0))
                    // Show expand button when sidebar is collapsed
                    .when(sidebar_collapsed, |this| {
                        let entity_toggle_clone = entity_toggle.clone();
                        this.child(
                            div()
                                .id("expand-sidebar-btn")
                                .w(px(28.0))
                                .h(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .hover(|s| s.bg(Theme::BG_TERTIARY))
                                .child(icon("\u{E700}")) // Hamburger menu icon
                                .on_click(move |_event, _window, cx| {
                                    entity_toggle_clone.update(cx, |fm, cx| {
                                        fm.sidebar_collapsed = false;
                                        cx.notify();
                                    });
                                })
                        )
                    })
                    // Draggable area with app info when sidebar is collapsed
                    .child(
                        div()
                            .id("titlebar-drag")
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .window_control_area(WindowControlArea::Drag)
                            .when(sidebar_collapsed, |this| {
                                this.child(
                                    icon("\u{E8B7}") // Folder icon
                                        .text_color(Theme::ACCENT_DIM)
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(Theme::TEXT_PRIMARY)
                                        .child("File Manager")
                                )
                            })
                    )
            )
            // Right side - window controls
            .child(
                div()
                    .id("window-controls")
                    .h_full()
                    .flex()
                    .items_center()
                    // Minimize button
                    .child(
                        div()
                            .id("minimize-btn")
                            .w(px(46.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::BG_TERTIARY))
                            .child(icon("\u{E921}")) // Minimize icon
                            .on_click(|_ev, window, _cx| {
                                window.minimize_window();
                            })
                    )
                    // Maximize button
                    .child(
                        div()
                            .id("maximize-btn")
                            .w(px(46.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::BG_TERTIARY))
                            .child(icon("\u{E922}")) // Maximize icon
                            .on_click(|_ev, window, _cx| {
                                window.toggle_fullscreen();
                            })
                    )
                    // Close button
                    .child(
                        div()
                            .id("close-btn")
                            .w(px(46.0))
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::ERROR))
                            .child(icon("\u{E8BB}")) // Close icon
                            .on_click(|_ev, _window, cx| {
                                cx.quit();
                            })
                    )
            )
    }

    /// Renders the main toolbar with navigation and view controls
    pub fn render_toolbar(&self, entity: &Entity<Self>, _cx: &mut Context<Self>) -> impl IntoElement {
        let current_path = self.current_path.clone();
        let view_mode = self.view_mode;
        let can_back = self.can_go_back();
        let can_forward = self.can_go_forward();
        let can_up = self.can_go_up();
        let show_hidden = self.show_hidden;

        let entity_back = entity.clone();
        let entity_fwd = entity.clone();
        let entity_up = entity.clone();
        let entity_refresh = entity.clone();
        let entity_list = entity.clone();
        let entity_details = entity.clone();
        let entity_new_folder = entity.clone();
        let entity_hidden = entity.clone();
        let entity_nav = entity.clone();

        div()
            .id("toolbar")
            .w_full()
            .h(px(44.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .bg(Theme::BG_SECONDARY)
            .border_b_1()
            .border_color(Theme::BORDER)
            // Back button
            .child({
                let btn = div()
                    .id("back-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .opacity(if can_back { 1.0 } else { 0.4 })
                    .hover(|s| s.bg(Theme::BG_TERTIARY))
                    .child("←");
                if can_back {
                    btn.on_click(move |_event, _window, cx| {
                        entity_back.update(cx, |fm, cx| fm.go_back(cx));
                    })
                } else {
                    btn
                }
            })
            // Forward button
            .child({
                let btn = div()
                    .id("fwd-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .opacity(if can_forward { 1.0 } else { 0.4 })
                    .hover(|s| s.bg(Theme::BG_TERTIARY))
                    .child("→");
                if can_forward {
                    btn.on_click(move |_event, _window, cx| {
                        entity_fwd.update(cx, |fm, cx| fm.go_forward(cx));
                    })
                } else {
                    btn
                }
            })
            // Up button
            .child({
                let btn = div()
                    .id("up-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .opacity(if can_up { 1.0 } else { 0.4 })
                    .hover(|s| s.bg(Theme::BG_TERTIARY))
                    .child("↑");
                if can_up {
                    btn.on_click(move |_event, _window, cx| {
                        entity_up.update(cx, |fm, cx| fm.go_up(cx));
                    })
                } else {
                    btn
                }
            })
            // Refresh button
            .child(
                div()
                    .id("refresh-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .hover(|s| s.bg(Theme::BG_TERTIARY))
                    .child("↻")
                    .on_click(move |_event, _window, cx| {
                        entity_refresh.update(cx, |fm, cx| {
                            fm.refresh_directory();
                            cx.notify();
                        });
                    })
            )
            // Separator
            .child(toolbar_separator())
            // Breadcrumbs
            .children(render_breadcrumbs(&current_path, &entity_nav))
            // Spacer
            .child(div().flex_1())
            // New folder button
            .child(
                div()
                    .id("new-folder-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .hover(|s| s.bg(Theme::BG_TERTIARY))
                    .child(icon("\u{E8F4}")) // NewFolder icon
                    .on_click(move |_event, _window, cx| {
                        entity_new_folder.update(cx, |fm, cx| fm.create_new_folder(cx));
                    })
            )
            // Toggle hidden files button
            .child(
                div()
                    .id("hidden-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .bg(if show_hidden { Theme::ACCENT_DIM } else { Theme::TRANSPARENT })
                    .hover(|s| s.bg(Theme::BG_TERTIARY))
                    .child(icon("\u{ED1A}")) // Hide/View icon
                    .on_click(move |_event, _window, cx| {
                        entity_hidden.update(cx, |fm, cx| fm.toggle_hidden_files(cx));
                    })
            )
            // Separator
            .child(toolbar_separator())
            // View mode buttons
            .child(
                div()
                    .id("list-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .bg(if view_mode == ViewMode::List { Theme::ACCENT_DIM } else { Theme::BG_TERTIARY })
                    .hover(|s| s.bg(Theme::BG_ELEVATED))
                    .child("☰")
                    .on_click(move |_event, _window, cx| {
                        entity_list.update(cx, |fm, cx| fm.set_view_mode(ViewMode::List, cx));
                    })
            )
            .child(
                div()
                    .id("details-btn")
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .bg(if view_mode == ViewMode::Details { Theme::ACCENT_DIM } else { Theme::BG_TERTIARY })
                    .hover(|s| s.bg(Theme::BG_ELEVATED))
                    .child("≡")
                    .on_click(move |_event, _window, cx| {
                        entity_details.update(cx, |fm, cx| fm.set_view_mode(ViewMode::Details, cx));
                    })
            )
    }
}

/// Renders breadcrumb navigation
fn render_breadcrumbs(current_path: &PathBuf, entity: &Entity<FileManager>) -> Vec<AnyElement> {
    let mut breadcrumbs: Vec<AnyElement> = Vec::new();
    let mut accumulated_path = PathBuf::new();
    
    for (idx, component) in current_path.components().enumerate() {
        let component_str = component.as_os_str().to_string_lossy().to_string();
        accumulated_path.push(&component_str);
        let nav_path = accumulated_path.clone();
        let entity_nav = entity.clone();
        
        // Add separator before component (except first)
        if idx > 0 {
            breadcrumbs.push(
                div()
                    .text_color(Theme::TEXT_DISABLED)
                    .text_size(px(13.0))
                    .child(">")
                    .into_any_element()
            );
        }
        
        // Add the clickable breadcrumb
        breadcrumbs.push(
            div()
                .id(ElementId::Name(format!("breadcrumb-{}", idx).into()))
                .px(px(6.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .text_size(px(13.0))
                .hover(|s| s.bg(Theme::BG_TERTIARY))
                .child(component_str)
                .on_click(move |_event, _window, cx| {
                    entity_nav.update(cx, |fm, cx| {
                        fm.navigate_to(nav_path.clone(), cx);
                    });
                })
                .into_any_element()
        );
    }
    
    breadcrumbs
}

/// Creates a separator for toolbars
fn toolbar_separator() -> Div {
    div()
        .text_color(Theme::TEXT_DISABLED)
        .text_size(px(16.0))
        .px(px(4.0))
        .child("|")
}
