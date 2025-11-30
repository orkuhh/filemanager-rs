use gpui::*;
use std::path::PathBuf;

use crate::app::FileManager;
use crate::fs::{get_drives, DriveInfo, Icons, get_place_icon, get_drive_icon};
use crate::ui::theme::Theme;
use crate::ui::components::icon;

impl FileManager {
    /// Renders the sidebar with drives, places, and recently used
    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let entity_toggle = cx.entity().clone();
        let current_path = self.current_path.clone();
        
        div()
            .id("sidebar")
            .w(px(200.0))
            .h_full()
            .bg(Theme::BG_SECONDARY)
            .border_r_1()
            .border_color(Theme::BORDER)
            .flex()
            .flex_col()
            // Sidebar header (titlebar area for sidebar)
            .child(
                div()
                    .id("sidebar-header")
                    .w_full()
                    .h(px(32.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(Theme::BORDER)
                    // App icon and title (draggable)
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .window_control_area(WindowControlArea::Drag)
                            .child(
                                icon("\u{E8B7}") // Folder icon
                                    .text_color(Theme::ACCENT_DIM)
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(Theme::TEXT_PRIMARY)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("File Manager")
                            )
                    )
                    // Collapse button
                    .child(
                        div()
                            .id("collapse-btn")
                            .w(px(24.0))
                            .h(px(24.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::BG_TERTIARY))
                            .child(icon("\u{E76B}")) // ChevronLeft icon
                            .on_click(move |_event, _window, cx| {
                                entity_toggle.update(cx, |fm, cx| {
                                    fm.sidebar_collapsed = true;
                                    cx.notify();
                                });
                            })
                    )
            )
            // Scrollable content
            .child(
                div()
                    .id("sidebar-content")
                    .flex_1()
                    .overflow_y_scroll()
                    .p(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    // Drives section
                    .child(sidebar_section_header("Drives"))
                    .children(render_drives(&entity, &current_path))
                    .child(div().h(px(12.0)))
                    // Places section
                    .child(sidebar_section_header("Places"))
                    .children(render_places(&entity, &current_path))
                    .child(div().h(px(12.0)))
                    // Recently Used section
                    .child(sidebar_section_header("Recently Used"))
                    .children(self.render_recently_used(&entity, &current_path))
            )
    }

    /// Renders the recently used section items
    fn render_recently_used(&self, entity: &Entity<Self>, current_path: &PathBuf) -> Vec<impl IntoElement> {
        if self.recently_used.is_empty() {
            return vec![
                sidebar_item_empty("No recent folders")
            ];
        }
        
        self.recently_used
            .iter()
            .enumerate()
            .filter(|(_, path)| path.exists())
            .map(|(idx, path)| {
                let name = path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string_lossy().to_string());
                let is_current = current_path == path;
                let entity_clone = entity.clone();
                let path_clone = path.clone();
                
                sidebar_item(
                    &format!("recent-{}", idx),
                    Icons::FOLDER,
                    &name,
                    is_current,
                    move |_event, _window, cx| {
                        entity_clone.update(cx, |fm, cx| {
                            fm.navigate_to(path_clone.clone(), cx);
                        });
                    }
                )
            })
            .collect()
    }
}

/// Renders sidebar section header
fn sidebar_section_header(title: &'static str) -> Div {
    div()
        .px(px(8.0))
        .py(px(6.0))
        .text_size(px(11.0))
        .text_color(Theme::TEXT_SECONDARY)
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

/// Renders the places section items
fn render_places(entity: &Entity<FileManager>, current_path: &PathBuf) -> Vec<impl IntoElement> {
    let mut items = Vec::new();
    
    let locations: [(Option<PathBuf>, &str, &str); 6] = [
        (dirs_next::desktop_dir(), "Desktop", "Desktop"),
        (dirs_next::document_dir(), "Documents", "Documents"),
        (dirs_next::download_dir(), "Downloads", "Downloads"),
        (dirs_next::picture_dir(), "Pictures", "Pictures"),
        (dirs_next::audio_dir(), "Music", "Music"),
        (dirs_next::video_dir(), "Videos", "Videos"),
    ];

    for (path_opt, place_type, label) in locations {
        if let Some(path) = path_opt {
            if path.exists() {
                let is_current = current_path == &path;
                let entity_clone = entity.clone();
                let path_clone = path.clone();
                let icon_char = get_place_icon(place_type);
                
                items.push(
                    sidebar_item(
                        &format!("place-{}", label),
                        icon_char,
                        label,
                        is_current,
                        move |_event, _window, cx| {
                            entity_clone.update(cx, |fm, cx| {
                                fm.navigate_to(path_clone.clone(), cx);
                            });
                        }
                    )
                );
            }
        }
    }
    
    items
}

/// Renders the drives section items
fn render_drives(entity: &Entity<FileManager>, current_path: &PathBuf) -> Vec<impl IntoElement> {
    get_drives()
        .into_iter()
        .map(|drive: DriveInfo| {
            let display_name = drive.display_name();
            let is_current = current_path.starts_with(&drive.path);
            let entity_clone = entity.clone();
            let drive_path = drive.path.clone();
            let icon_char = get_drive_icon(drive.drive_type);
            
            sidebar_item(
                &format!("drive-{}", drive.letter),
                icon_char,
                &display_name,
                is_current,
                move |_event, _window, cx| {
                    entity_clone.update(cx, |fm, cx| {
                        fm.navigate_to(drive_path.clone(), cx);
                    });
                }
            )
        })
        .collect()
}

/// Creates a standard sidebar item
fn sidebar_item<F>(
    id: &str,
    icon_char: &'static str,
    label: &str,
    is_current: bool,
    on_click: F
) -> Stateful<Div>
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    div()
        .id(SharedString::from(id.to_string()))
        .w_full()
        .h(px(28.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .text_size(px(13.0))
        .bg(if is_current { Theme::ACCENT_DIM } else { Theme::TRANSPARENT })
        .text_color(if is_current { Theme::TEXT_PRIMARY } else { Theme::TEXT_SECONDARY })
        .hover(|s| s.bg(Theme::BG_TERTIARY))
        .child(icon(icon_char))
        .child(label.to_string())
        .on_click(on_click)
}

/// Creates an empty state item for sidebar sections
fn sidebar_item_empty(message: &'static str) -> Stateful<Div> {
    div()
        .id("sidebar-empty")
        .w_full()
        .h(px(28.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .text_size(px(12.0))
        .text_color(Theme::TEXT_DISABLED)
        .child(message)
}
