use gpui::*;
use gpui::prelude::FluentBuilder;
use std::path::PathBuf;
use std::fs;

use crate::fs::{FileEntry, list_directory};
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

/// Context menu position and visibility
#[derive(Clone, Default)]
pub struct ContextMenu {
    pub visible: bool,
    pub position: Point<Pixels>,
    #[allow(dead_code)]
    pub target_index: Option<usize>,
}

/// Rename state
#[derive(Clone, Default)]
pub struct RenameState {
    pub active: bool,
    pub index: usize,
    pub new_name: String,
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
    pub show_hidden: bool,
    pub context_menu: ContextMenu,
    pub rename_state: RenameState,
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
            show_hidden: false,
            context_menu: ContextMenu::default(),
            rename_state: RenameState::default(),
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
                // Filter hidden files if not showing them
                if !self.show_hidden {
                    entries.retain(|e| !e.name.starts_with('.') && !e.is_hidden);
                }
                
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

    /// Toggle hidden files visibility
    pub fn toggle_hidden_files(&mut self, cx: &mut Context<Self>) {
        self.show_hidden = !self.show_hidden;
        self.refresh_directory();
        cx.notify();
    }

    /// Create a new folder in current directory
    pub fn create_new_folder(&mut self, cx: &mut Context<Self>) {
        let mut folder_name = "New Folder".to_string();
        let mut counter = 1;
        let mut new_path = self.current_path.join(&folder_name);
        
        // Find unique name
        while new_path.exists() {
            folder_name = format!("New Folder ({})", counter);
            new_path = self.current_path.join(&folder_name);
            counter += 1;
        }
        
        match fs::create_dir(&new_path) {
            Ok(_) => {
                self.refresh_directory();
                // Find and select the new folder, then start rename
                if let Some(idx) = self.entries.iter().position(|e| e.path == new_path) {
                    self.selected_indices = vec![idx];
                    self.start_rename(idx, cx);
                }
            }
            Err(e) => {
                self.error_message = Some(format!("Failed to create folder: {}", e));
            }
        }
        cx.notify();
    }

    /// Create a new file in current directory
    pub fn create_new_file(&mut self, cx: &mut Context<Self>) {
        let mut file_name = "New File.txt".to_string();
        let mut counter = 1;
        let mut new_path = self.current_path.join(&file_name);
        
        while new_path.exists() {
            file_name = format!("New File ({}).txt", counter);
            new_path = self.current_path.join(&file_name);
            counter += 1;
        }
        
        match fs::File::create(&new_path) {
            Ok(_) => {
                self.refresh_directory();
                if let Some(idx) = self.entries.iter().position(|e| e.path == new_path) {
                    self.selected_indices = vec![idx];
                    self.start_rename(idx, cx);
                }
            }
            Err(e) => {
                self.error_message = Some(format!("Failed to create file: {}", e));
            }
        }
        cx.notify();
    }

    /// Start renaming the item at given index
    pub fn start_rename(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(entry) = self.entries.get(index) {
            self.rename_state = RenameState {
                active: true,
                index,
                new_name: entry.name.clone(),
            };
            cx.notify();
        }
    }

    /// Confirm the rename operation
    pub fn confirm_rename(&mut self, cx: &mut Context<Self>) {
        if !self.rename_state.active {
            return;
        }
        
        let new_name = self.rename_state.new_name.trim().to_string();
        if new_name.is_empty() {
            self.cancel_rename(cx);
            return;
        }
        
        if let Some(entry) = self.entries.get(self.rename_state.index) {
            let new_path = entry.path.parent()
                .map(|p| p.join(&new_name))
                .unwrap_or_else(|| PathBuf::from(&new_name));
            
            if new_path != entry.path {
                if new_path.exists() {
                    self.error_message = Some(format!("'{}' already exists", new_name));
                } else {
                    match fs::rename(&entry.path, &new_path) {
                        Ok(_) => {
                            self.refresh_directory();
                            // Re-select the renamed item
                            if let Some(idx) = self.entries.iter().position(|e| e.path == new_path) {
                                self.selected_indices = vec![idx];
                            }
                        }
                        Err(e) => {
                            self.error_message = Some(format!("Failed to rename: {}", e));
                        }
                    }
                }
            }
        }
        
        self.rename_state = RenameState::default();
        cx.notify();
    }

    /// Cancel rename operation
    pub fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.rename_state = RenameState::default();
        cx.notify();
    }

    /// Update rename text
    #[allow(dead_code)]
    pub fn update_rename_text(&mut self, text: String, cx: &mut Context<Self>) {
        self.rename_state.new_name = text;
        cx.notify();
    }

    /// Show context menu at position
    pub fn show_context_menu(&mut self, position: Point<Pixels>, target_index: Option<usize>, cx: &mut Context<Self>) {
        // If right-clicking on an item, select it
        if let Some(idx) = target_index {
            if !self.selected_indices.contains(&idx) {
                self.selected_indices = vec![idx];
            }
        }
        
        self.context_menu = ContextMenu {
            visible: true,
            position,
            target_index,
        };
        cx.notify();
    }

    /// Hide context menu
    pub fn hide_context_menu(&mut self, cx: &mut Context<Self>) {
        self.context_menu.visible = false;
        cx.notify();
    }

    /// Handle keyboard events
    pub fn handle_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        // If renaming, handle rename-specific keys
        if self.rename_state.active {
            match &event.keystroke.key {
                key if key == "escape" => {
                    self.cancel_rename(cx);
                    return true;
                }
                key if key == "enter" => {
                    self.confirm_rename(cx);
                    return true;
                }
                _ => return false, // Let text input handle other keys
            }
        }
        
        // Hide context menu on any key
        if self.context_menu.visible {
            self.hide_context_menu(cx);
        }
        
        let ctrl = event.keystroke.modifiers.control;
        let shift = event.keystroke.modifiers.shift;
        
        match event.keystroke.key.as_str() {
            // Navigation
            "backspace" => {
                self.go_up(cx);
                true
            }
            "enter" => {
                self.open_selected(cx);
                true
            }
            
            // Selection with arrow keys
            "up" => {
                self.select_previous(cx);
                true
            }
            "down" => {
                self.select_next(cx);
                true
            }
            "home" => {
                if !self.entries.is_empty() {
                    self.select(0, cx);
                }
                true
            }
            "end" => {
                if !self.entries.is_empty() {
                    self.select(self.entries.len() - 1, cx);
                }
                true
            }
            
            // File operations
            "delete" => {
                if shift {
                    // Permanent delete (not implemented yet - could add confirm dialog)
                    self.delete_selected(cx);
                } else {
                    self.delete_selected(cx);
                }
                true
            }
            "f2" => {
                if self.selected_indices.len() == 1 {
                    self.start_rename(self.selected_indices[0], cx);
                }
                true
            }
            "f5" => {
                self.refresh_directory();
                cx.notify();
                true
            }
            
            // Ctrl shortcuts
            "a" if ctrl => {
                self.select_all(cx);
                true
            }
            "c" if ctrl => {
                self.copy_selected(cx);
                true
            }
            "x" if ctrl => {
                self.cut_selected(cx);
                true
            }
            "v" if ctrl => {
                self.paste(cx);
                true
            }
            "n" if ctrl && shift => {
                self.create_new_folder(cx);
                true
            }
            "h" if ctrl => {
                self.toggle_hidden_files(cx);
                true
            }
            
            // Escape to clear selection
            "escape" => {
                self.clear_selection(cx);
                true
            }
            
            _ => false,
        }
    }

    /// Select previous item
    pub fn select_previous(&mut self, cx: &mut Context<Self>) {
        if self.entries.is_empty() {
            return;
        }
        
        let new_index = if self.selected_indices.is_empty() {
            self.entries.len() - 1
        } else {
            let current = self.selected_indices[0];
            if current > 0 { current - 1 } else { 0 }
        };
        
        self.selected_indices = vec![new_index];
        cx.notify();
    }

    /// Select next item
    pub fn select_next(&mut self, cx: &mut Context<Self>) {
        if self.entries.is_empty() {
            return;
        }
        
        let new_index = if self.selected_indices.is_empty() {
            0
        } else {
            let current = self.selected_indices[0];
            if current < self.entries.len() - 1 { current + 1 } else { current }
        };
        
        self.selected_indices = vec![new_index];
        cx.notify();
    }
}

impl Render for FileManager {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.entries.clone();
        let selected = self.selected_indices.clone();
        let clipboard_paths = self.clipboard.paths.clone();
        let clipboard_op = self.clipboard.operation;
        let view_mode = self.view_mode;
        let sidebar_collapsed = self.sidebar_collapsed;
        let context_menu_visible = self.context_menu.visible;
        let context_menu_position = self.context_menu.position;
        let rename_state = self.rename_state.clone();

        let entity = cx.entity().clone();
        let entity_sidebar_toggle = cx.entity().clone();
        let entity_key = cx.entity().clone();
        let entity_context = cx.entity().clone();

        div()
            .id("main")
            .size_full()
            .flex()
            .flex_row()
            .bg(Theme::BG_PRIMARY)
            .text_color(Theme::TEXT_PRIMARY)
            .key_context("FileManager")
            .on_key_down(move |event, _window, cx| {
                entity_key.update(cx, |fm, cx| {
                    fm.handle_key_down(event, cx);
                });
            })
            .on_mouse_down(MouseButton::Left, {
                let entity_click = entity.clone();
                move |_event, _window, cx| {
                    entity_click.update(cx, |fm, cx| {
                        if fm.context_menu.visible {
                            fm.hide_context_menu(cx);
                        }
                    });
                }
            })
            // Sidebar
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
                    // Custom titlebar
                    .child(self.render_titlebar(sidebar_collapsed, entity_sidebar_toggle, cx))
                    // Toolbar
                    .child(self.render_toolbar(&entity, cx))
                    // File list area
                    .child(
                        div()
                            .id("file-list-container")
                            .flex_1()
                            .w_full()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .on_mouse_down(MouseButton::Right, {
                                let entity_ctx = entity_context.clone();
                                move |event, _window, cx| {
                                    entity_ctx.update(cx, |fm, cx| {
                                        fm.show_context_menu(event.position, None, cx);
                                    });
                                }
                            })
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
                                            let is_renaming = rename_state.active && rename_state.index == index;
                                            self.render_file_row(entry.clone(), index, is_selected, is_cut, is_renaming, &rename_state, view_mode, &entity, cx)
                                        })
                                    )
                            )
                    )
                    // Status bar
                    .child(self.render_status_bar())
            )
            // Context menu overlay
            .when(context_menu_visible, |this| {
                this.child(self.render_context_menu(context_menu_position, &entity_context, cx))
            })
    }
}

