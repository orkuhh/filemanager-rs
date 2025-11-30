use gpui::*;

use crate::app::{FileManager, ViewMode, SortBy, RenameState};
use crate::fs::{FileEntry, get_icon_for_path};
use crate::ui::theme::Theme;
use crate::ui::components::icon;

impl FileManager {
    /// Renders the column headers for Details view
    pub fn render_column_headers(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let sort_by = self.sort_by;
        let sort_ascending = self.sort_ascending;
        
        let entity_name = cx.entity().clone();
        let entity_type = cx.entity().clone();
        let entity_size = cx.entity().clone();
        let entity_modified = cx.entity().clone();

        let sort_indicator = |col: SortBy| -> &'static str {
            if sort_by == col {
                if sort_ascending { " ▲" } else { " ▼" }
            } else {
                ""
            }
        };

        div()
            .id("column-headers")
            .w_full()
            .h(px(28.0))
            .px(px(16.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .bg(Theme::BG_SECONDARY)
            .border_b_1()
            .border_color(Theme::BORDER)
            .text_size(px(12.0))
            .text_color(Theme::TEXT_SECONDARY)
            .font_weight(FontWeight::MEDIUM)
            // Icon spacer
            .child(div().w(px(20.0)))
            // Name column
            .child(
                div()
                    .id("col-name")
                    .flex_1()
                    .cursor_pointer()
                    .hover(|s| s.text_color(Theme::TEXT_PRIMARY))
                    .child(format!("Name{}", sort_indicator(SortBy::Name)))
                    .on_click(move |_event, _window, cx| {
                        entity_name.update(cx, |fm, cx| fm.set_sort(SortBy::Name, cx));
                    })
            )
            // Type column
            .child(
                div()
                    .id("col-type")
                    .w(px(80.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(Theme::TEXT_PRIMARY))
                    .child(format!("Type{}", sort_indicator(SortBy::Type)))
                    .on_click(move |_event, _window, cx| {
                        entity_type.update(cx, |fm, cx| fm.set_sort(SortBy::Type, cx));
                    })
            )
            // Size column
            .child(
                div()
                    .id("col-size")
                    .w(px(80.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(Theme::TEXT_PRIMARY))
                    .child(format!("Size{}", sort_indicator(SortBy::Size)))
                    .on_click(move |_event, _window, cx| {
                        entity_size.update(cx, |fm, cx| fm.set_sort(SortBy::Size, cx));
                    })
            )
            // Modified column
            .child(
                div()
                    .id("col-modified")
                    .w(px(140.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(Theme::TEXT_PRIMARY))
                    .child(format!("Modified{}", sort_indicator(SortBy::Modified)))
                    .on_click(move |_event, _window, cx| {
                        entity_modified.update(cx, |fm, cx| fm.set_sort(SortBy::Modified, cx));
                    })
            )
    }

    /// Renders a single file row
    pub fn render_file_row(
        &self,
        entry: FileEntry,
        index: usize,
        is_selected: bool,
        is_cut: bool,
        is_renaming: bool,
        rename_state: &RenameState,
        view_mode: ViewMode,
        entity: &Entity<Self>,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let icon_char = get_icon_for_path(&entry.path, entry.is_dir);
        let text_color = if is_cut { Theme::TEXT_DISABLED } else { Theme::TEXT_PRIMARY };
        let name = entry.name.clone();
        let file_type = entry.file_type().to_string();
        let size = entry.formatted_size();
        let modified = entry.formatted_modified();
        let is_dir = entry.is_dir;
        let rename_text = rename_state.new_name.clone();
        
        let entity_click = entity.clone();
        let entity_right_click = entity.clone();
        
        let base = div()
            .id(SharedString::from(format!("file-{}", index)))
            .w_full()
            .h(px(28.0))
            .px(px(8.0))
            .flex()
            .items_center()
            .rounded(px(4.0))
            .cursor_pointer()
            .bg(if is_selected { Theme::ACCENT_DIM } else { Theme::TRANSPARENT })
            .hover(|s| s.bg(Theme::BG_TERTIARY))
            .text_color(text_color)
            .text_size(px(13.0))
            .on_mouse_down(MouseButton::Right, move |event, _window, cx| {
                let pos = event.position;
                entity_right_click.update(cx, |fm, cx| {
                    fm.show_context_menu(pos, Some(index), cx);
                });
            });

        // Render name cell - either editable or static
        let name_cell = if is_renaming {
            div()
                .flex_1()
                .overflow_hidden()
                .child(
                    div()
                        .w_full()
                        .h(px(22.0))
                        .px(px(4.0))
                        .bg(Theme::BG_ELEVATED)
                        .border_1()
                        .border_color(Theme::ACCENT_DIM)
                        .rounded(px(2.0))
                        .text_color(Theme::TEXT_PRIMARY)
                        .child(rename_text)
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .overflow_hidden()
                .child(name)
                .into_any_element()
        };

        let row = match view_mode {
            ViewMode::List => {
                // Simple view: just icon and name
                base
                    .gap(px(8.0))
                    .child(
                        icon(icon_char)
                            .text_color(if is_dir { Theme::FOLDER } else { Theme::FILE })
                    )
                    .child(name_cell)
            }
            ViewMode::Details => {
                // Detailed view: icon, name, type, size, modified date
                base
                    .gap(px(12.0))
                    .child(
                        icon(icon_char)
                            .text_color(if is_dir { Theme::FOLDER } else { Theme::FILE })
                    )
                    .child(name_cell)
                    .child(
                        div()
                            .w(px(80.0))
                            .text_size(px(12.0))
                            .text_color(Theme::TEXT_SECONDARY)
                            .child(file_type)
                    )
                    .child(
                        div()
                            .w(px(80.0))
                            .text_size(px(12.0))
                            .text_color(Theme::TEXT_SECONDARY)
                            .child(size)
                    )
                    .child(
                        div()
                            .w(px(140.0))
                            .text_size(px(12.0))
                            .text_color(Theme::TEXT_SECONDARY)
                            .child(modified)
                    )
            }
        };

        row.on_click(move |event, _window, cx| {
            entity_click.update(cx, |fm, cx| {
                // Double-click detection via click count
                if event.click_count() == 2 {
                    fm.selected_indices = vec![index];
                    fm.open_selected(cx);
                } else if event.modifiers().control {
                    fm.toggle_select(index, cx);
                } else {
                    fm.select(index, cx);
                }
            });
        })
    }

    /// Renders the status bar
    pub fn render_status_bar(&self) -> impl IntoElement {
        let item_count = self.entries.len();
        let selected_count = self.selected_indices.len();
        let error_msg = self.error_message.clone();

        let status = div()
            .id("status-bar")
            .w_full()
            .h(px(28.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .bg(Theme::BG_PRIMARY)
            .border_t_1()
            .border_color(Theme::BORDER)
            .text_size(px(12.0))
            .text_color(Theme::TEXT_SECONDARY)
            .child(format!("{} items", item_count));
        
        let status = if selected_count > 0 {
            status.child(format!("{} selected", selected_count))
        } else {
            status
        };
        
        if let Some(err) = error_msg {
            status.child(
                div()
                    .flex_1()
                    .text_color(Theme::ERROR)
                    .child(err)
            )
        } else {
            status
        }
    }
}
