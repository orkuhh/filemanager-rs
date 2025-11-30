use gpui::*;
use gpui::prelude::FluentBuilder;
use std::path::PathBuf;
use std::fs;

use crate::fs::{FileEntry, list_directory, get_drives, DriveInfo, Icons, get_icon_for_path, get_place_icon, get_drive_icon};
use crate::ui::theme::Theme;

/// Clipboard operation type
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum ClipboardOp {
    Copy,
    Cut,
}

/// Application clipboard state
#[derive(Clone, Default)]
pub struct Clipboard {
    pub paths: Vec<PathBuf>,
    pub operation: Option<ClipboardOp>,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum ViewMode {
    List,
    Details,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum SortBy {
    Name,
    Size,
    Modified,
    Type,
}

/// Main File Manager View
pub struct FileManager {
    pub current_path: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected_indices: Vec<usize>,
    pub history: Vec<PathBuf>,
    pub history_index: usize,
    pub view_mode: ViewMode,
    pub sort_by: SortBy,
    pub sort_ascending: bool,
    pub clipboard: Clipboard,
    pub error_message: Option<String>,
    pub search_query: String,
    pub search_active: bool,
    pub recently_used: Vec<PathBuf>,
    pub sidebar_collapsed: bool,
}

impl FileManager {
    pub fn new() -> Self {
        let initial_path = dirs_next::home_dir()
            .unwrap_or_else(|| PathBuf::from("C:\\"));
        
        let mut app = Self {
            current_path: initial_path.clone(),
            entries: Vec::new(),
            selected_indices: Vec::new(),
            history: vec![initial_path.clone()],
            history_index: 0,
            view_mode: ViewMode::Details,
            sort_by: SortBy::Name,
            sort_ascending: true,
            clipboard: Clipboard::default(),
            error_message: None,
            search_query: String::new(),
            search_active: false,
            recently_used: Vec::new(),
            sidebar_collapsed: false,
        };
        
        app.refresh_directory();
        app
    }

    /// Add a path to recently used list
    fn add_to_recently_used(&mut self, path: &PathBuf) {
        // Remove if already exists
        self.recently_used.retain(|p| p != path);
        // Add to front
        self.recently_used.insert(0, path.clone());
        // Keep only last 10
        self.recently_used.truncate(10);
    }

    // Navigation
    pub fn navigate_to(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if path.is_dir() {
            if self.history_index < self.history.len() - 1 {
                self.history.truncate(self.history_index + 1);
            }
            
            self.add_to_recently_used(&path);
            self.current_path = path.clone();
            self.history.push(path);
            self.history_index = self.history.len() - 1;
            self.selected_indices.clear();
            self.search_active = false;
            self.search_query.clear();
            
            self.refresh_directory();
            cx.notify();
        }
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.history_index > 0 {
            self.history_index -= 1;
            self.current_path = self.history[self.history_index].clone();
            self.selected_indices.clear();
            self.refresh_directory();
            cx.notify();
        }
    }

    pub fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.history_index < self.history.len() - 1 {
            self.history_index += 1;
            self.current_path = self.history[self.history_index].clone();
            self.selected_indices.clear();
            self.refresh_directory();
            cx.notify();
        }
    }

    pub fn go_up(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.current_path.parent() {
            self.navigate_to(parent.to_path_buf(), cx);
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        !self.history.is_empty() && self.history_index < self.history.len() - 1
    }

    pub fn can_go_up(&self) -> bool {
        self.current_path.parent().is_some()
    }

    pub fn refresh_directory(&mut self) {
        match list_directory(&self.current_path) {
            Ok(mut entries) => {
                if self.search_active && !self.search_query.is_empty() {
                    let query = self.search_query.to_lowercase();
                    entries.retain(|e| e.name.to_lowercase().contains(&query));
                }
                
                let sort_by = self.sort_by;
                let sort_ascending = self.sort_ascending;
                entries.sort_by(|a, b| {
                    match (a.is_dir, b.is_dir) {
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        _ => {
                            let cmp = match sort_by {
                                SortBy::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                                SortBy::Size => a.size.cmp(&b.size),
                                SortBy::Modified => a.modified.cmp(&b.modified),
                                SortBy::Type => a.extension.cmp(&b.extension),
                            };
                            if sort_ascending { cmp } else { cmp.reverse() }
                        }
                    }
                });
                
                self.entries = entries;
                self.error_message = None;
            }
            Err(e) => {
                self.error_message = Some(format!("Error: {}", e));
                self.entries.clear();
            }
        }
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        if self.selected_indices.len() == 1 {
            if let Some(entry) = self.entries.get(self.selected_indices[0]) {
                if entry.is_dir {
                    let path = entry.path.clone();
                    self.navigate_to(path, cx);
                } else {
                    let _ = open::that(&entry.path);
                }
            }
        }
    }

    #[allow(dead_code)]
    pub fn delete_selected(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self.selected_indices
            .iter()
            .filter_map(|&i| self.entries.get(i).map(|e| e.path.clone()))
            .collect();
        
        for path in paths {
            if let Err(e) = trash::delete(&path) {
                self.error_message = Some(format!("Failed to delete: {}", e));
                cx.notify();
                return;
            }
        }
        
        self.selected_indices.clear();
        self.refresh_directory();
        cx.notify();
    }

    pub fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected_indices = vec![index];
        cx.notify();
    }

    pub fn toggle_select(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(pos) = self.selected_indices.iter().position(|&x| x == index) {
            self.selected_indices.remove(pos);
        } else {
            self.selected_indices.push(index);
        }
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selected_indices = (0..self.entries.len()).collect();
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selected_indices.clear();
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn copy_selected(&mut self, cx: &mut Context<Self>) {
        self.clipboard.paths = self.selected_indices
            .iter()
            .filter_map(|&i| self.entries.get(i).map(|e| e.path.clone()))
            .collect();
        self.clipboard.operation = Some(ClipboardOp::Copy);
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn cut_selected(&mut self, cx: &mut Context<Self>) {
        self.clipboard.paths = self.selected_indices
            .iter()
            .filter_map(|&i| self.entries.get(i).map(|e| e.path.clone()))
            .collect();
        self.clipboard.operation = Some(ClipboardOp::Cut);
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn paste(&mut self, cx: &mut Context<Self>) {
        if self.clipboard.paths.is_empty() || self.clipboard.operation.is_none() {
            return;
        }

        let operation = self.clipboard.operation.unwrap();
        let dest_dir = self.current_path.clone();
        let mut had_error = false;

        for source_path in self.clipboard.paths.clone() {
            let file_name = source_path.file_name().unwrap_or_default();
            let mut dest_path = dest_dir.join(file_name);
            
            if dest_path.exists() && dest_path != source_path {
                dest_path = self.get_unique_path(&dest_path);
            }
            
            if dest_path == source_path {
                continue;
            }

            let result = match operation {
                ClipboardOp::Copy => self.copy_path(&source_path, &dest_path),
                ClipboardOp::Cut => fs::rename(&source_path, &dest_path),
            };

            if let Err(e) = result {
                self.error_message = Some(format!("Failed to paste: {}", e));
                had_error = true;
                break;
            }
        }

        if operation == ClipboardOp::Cut && !had_error {
            self.clipboard.paths.clear();
            self.clipboard.operation = None;
        }

        self.refresh_directory();
        cx.notify();
    }

    #[allow(dead_code)]
    fn copy_path(&self, source: &PathBuf, dest: &PathBuf) -> std::io::Result<()> {
        if source.is_dir() {
            self.copy_dir_recursive(source, dest)
        } else {
            fs::copy(source, dest)?;
            Ok(())
        }
    }

    #[allow(dead_code)]
    fn copy_dir_recursive(&self, source: &PathBuf, dest: &PathBuf) -> std::io::Result<()> {
        fs::create_dir_all(dest)?;
        
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let src_path = entry.path();
            let dest_path = dest.join(entry.file_name());
            
            if src_path.is_dir() {
                self.copy_dir_recursive(&src_path, &dest_path)?;
            } else {
                fs::copy(&src_path, &dest_path)?;
            }
        }
        
        Ok(())
    }

    #[allow(dead_code)]
    fn get_unique_path(&self, path: &PathBuf) -> PathBuf {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
        let parent = path.parent().unwrap();
        
        let mut counter = 1;
        loop {
            let new_name = format!("{} ({}){}", stem, counter, ext);
            let new_path = parent.join(new_name);
            if !new_path.exists() {
                return new_path;
            }
            counter += 1;
        }
    }

    #[allow(dead_code)]
    pub fn can_paste(&self) -> bool {
        !self.clipboard.paths.is_empty() && self.clipboard.operation.is_some()
    }

    pub fn set_view_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.view_mode = mode;
        cx.notify();
    }

    pub fn set_sort(&mut self, sort_by: SortBy, cx: &mut Context<Self>) {
        if self.sort_by == sort_by {
            // Toggle direction if clicking same column
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_by = sort_by;
            self.sort_ascending = true;
        }
        self.refresh_directory();
        cx.notify();
    }
}

impl Render for FileManager {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.entries.clone();
        let selected = self.selected_indices.clone();
        let current_path = self.current_path.clone();
        let clipboard_paths = self.clipboard.paths.clone();
        let clipboard_op = self.clipboard.operation;
        let view_mode = self.view_mode;
        let can_back = self.can_go_back();
        let can_forward = self.can_go_forward();
        let can_up = self.can_go_up();
        let item_count = self.entries.len();
        let selected_count = self.selected_indices.len();
        let error_msg = self.error_message.clone();
        let sidebar_collapsed = self.sidebar_collapsed;

        let entity = cx.entity().clone();
        let entity_back = cx.entity().clone();
        let entity_fwd = cx.entity().clone();
        let entity_up = cx.entity().clone();
        let entity_refresh = cx.entity().clone();
        let entity_list = cx.entity().clone();
        let entity_details = cx.entity().clone();
        let entity_sidebar_toggle = cx.entity().clone();

        div()
            .id("main")
            .size_full()
            .flex()
            .flex_row()  // Horizontal: sidebar | right panel
            .bg(Theme::BG_PRIMARY)
            .text_color(Theme::TEXT_PRIMARY)
            // Sidebar (full height including titlebar area)
            .when(!sidebar_collapsed, |this| {
                this.child(self.render_sidebar(cx))
            })
            // Right side: titlebar, toolbar, content, status bar
            .child(
                div()
                    .id("right-panel")
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    // Custom titlebar (only on right side now)
                    .child(self.render_titlebar(sidebar_collapsed, entity_sidebar_toggle, cx))
                    // Toolbar
                    .child(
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
                            // Separator between navigation and breadcrumbs
                            .child(
                                div()
                                    .text_color(Theme::TEXT_DISABLED)
                                    .text_size(px(16.0))
                                    .px(px(4.0))
                                    .child("|")
                            )
                            // Breadcrumbs
                            .children({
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
                            })
                            // Spacer to push view buttons to the right
                            .child(div().flex_1())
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
                    )
                    // File list area
                    .child(
                        div()
                            .id("file-list-container")
                            .flex_1()
                            .w_full()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            // Column headers (only in Details view)
                            .when(view_mode == ViewMode::Details, |this| {
                                this.child(self.render_column_headers(cx))
                            })
                            // File list
                            .child(
                                div()
                                    .id("file-list")
                                    .flex_1()
                                    .overflow_y_scroll()
                                    .p(px(8.0))
                                    .children(
                                        entries.iter().enumerate().map(|(index, entry)| {
                                            let is_selected = selected.contains(&index);
                                            let is_cut = clipboard_op == Some(ClipboardOp::Cut) 
                                                && clipboard_paths.contains(&entry.path);
                                            self.render_file_row(entry.clone(), index, is_selected, is_cut, view_mode, &entity, cx)
                                        })
                                    )
                            )
                    )
                    // Status bar
                    .child({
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
                    })
            )
    }
}

impl FileManager {
    /// Renders an icon using Segoe MDL2 Assets font
    fn icon(icon_char: &'static str) -> Div {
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

    /// Renders the custom titlebar with window controls
    fn render_titlebar(&self, sidebar_collapsed: bool, entity_toggle: Entity<Self>, _cx: &mut Context<Self>) -> impl IntoElement {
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
                                .child(Self::icon("\u{E700}")) // Hamburger menu icon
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
                                    Self::icon("\u{E8B7}") // Folder icon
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
                            .child(Self::icon("\u{E921}")) // Minimize icon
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
                            .child(Self::icon("\u{E922}")) // Maximize icon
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
                            .child(Self::icon("\u{E8BB}")) // Close icon
                            .on_click(|_ev, _window, cx| {
                                cx.quit();
                            })
                    )
            )
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
                                Self::icon("\u{E8B7}") // Folder icon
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
                            .child(Self::icon("\u{E76B}")) // ChevronLeft icon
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
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(6.0))
                            .text_size(px(11.0))
                            .text_color(Theme::TEXT_SECONDARY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Drives")
                    )
                    .children(self.render_drives(&entity, &current_path))
                    .child(div().h(px(12.0)))
                    // Places section
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(6.0))
                            .text_size(px(11.0))
                            .text_color(Theme::TEXT_SECONDARY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Places")
                    )
                    .children(self.render_places(&entity, &current_path))
                    .child(div().h(px(12.0)))
                    // Recently Used section
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(6.0))
                            .text_size(px(11.0))
                            .text_color(Theme::TEXT_SECONDARY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Recently Used")
                    )
                    .children(self.render_recently_used(&entity, &current_path))
            )
    }

    fn render_places(&self, entity: &Entity<Self>, current_path: &PathBuf) -> Vec<impl IntoElement> {
        let mut items: Vec<Stateful<Div>> = Vec::new();
        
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
                    let icon = get_place_icon(place_type);
                    
                    items.push(
                        div()
                            .id(SharedString::from(format!("place-{}", label)))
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
                            .child(Self::icon(icon))
                            .child(label)
                            .on_click(move |_event, _window, cx| {
                                entity_clone.update(cx, |fm, cx| {
                                    fm.navigate_to(path_clone.clone(), cx);
                                });
                            })
                    );
                }
            }
        }
        
        items
    }

    fn render_drives(&self, entity: &Entity<Self>, current_path: &PathBuf) -> Vec<impl IntoElement> {
        get_drives()
            .into_iter()
            .map(|drive: DriveInfo| {
                let display_name = drive.display_name();
                let is_current = current_path.starts_with(&drive.path);
                let entity_clone = entity.clone();
                let drive_path = drive.path.clone();
                let icon = get_drive_icon(drive.drive_type);
                
                div()
                    .id(SharedString::from(format!("drive-{}", drive.letter)))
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
                    .child(Self::icon(icon))
                    .child(display_name)
                    .on_click(move |_event, _window, cx| {
                        entity_clone.update(cx, |fm, cx| {
                            fm.navigate_to(drive_path.clone(), cx);
                        });
                    })
            })
            .collect()
    }

    fn render_recently_used(&self, entity: &Entity<Self>, current_path: &PathBuf) -> Vec<impl IntoElement> {
        if self.recently_used.is_empty() {
            return vec![
                div()
                    .id("recent-empty")
                    .w_full()
                    .h(px(28.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .text_size(px(12.0))
                    .text_color(Theme::TEXT_DISABLED)
                    .child("No recent folders")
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
                
                div()
                    .id(SharedString::from(format!("recent-{}", idx)))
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
                    .child(Self::icon(Icons::FOLDER))
                    .child(name)
                    .on_click(move |_event, _window, cx| {
                        entity_clone.update(cx, |fm, cx| {
                            fm.navigate_to(path_clone.clone(), cx);
                        });
                    })
            })
            .collect()
    }

    fn render_column_headers(&self, cx: &mut Context<Self>) -> impl IntoElement {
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

    fn render_file_row(
        &self,
        entry: FileEntry,
        index: usize,
        is_selected: bool,
        is_cut: bool,
        view_mode: ViewMode,
        entity: &Entity<Self>,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let icon = get_icon_for_path(&entry.path, entry.is_dir);
        let text_color = if is_cut { Theme::TEXT_DISABLED } else { Theme::TEXT_PRIMARY };
        let name = entry.name.clone();
        let file_type = entry.file_type().to_string();
        let size = entry.formatted_size();
        let modified = entry.formatted_modified();
        let is_dir = entry.is_dir;
        
        let entity_click = entity.clone();
        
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
            .text_size(px(13.0));

        let row = match view_mode {
            ViewMode::List => {
                // Simple view: just icon and name
                base
                    .gap(px(8.0))
                    .child(
                        Self::icon(icon)
                            .text_color(if is_dir { Theme::FOLDER } else { Theme::FILE })
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .child(name)
                    )
            }
            ViewMode::Details => {
                // Detailed view: icon, name, type, size, modified date
                base
                    .gap(px(12.0))
                    .child(
                        Self::icon(icon)
                            .text_color(if is_dir { Theme::FOLDER } else { Theme::FILE })
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .child(name)
                    )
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
}
