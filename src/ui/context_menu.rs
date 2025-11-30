use gpui::*;
use gpui::prelude::FluentBuilder;

use crate::app::FileManager;
use crate::ui::theme::Theme;
use crate::ui::components::icon_small;

impl FileManager {
    /// Render the context menu
    pub fn render_context_menu(&self, position: Point<Pixels>, entity: &Entity<Self>, _cx: &mut Context<Self>) -> impl IntoElement {
        let has_selection = !self.selected_indices.is_empty();
        let single_selection = self.selected_indices.len() == 1;
        let can_paste = self.can_paste();
        
        let entity_open = entity.clone();
        let entity_cut = entity.clone();
        let entity_copy = entity.clone();
        let entity_paste = entity.clone();
        let entity_delete = entity.clone();
        let entity_rename = entity.clone();
        let entity_new_folder = entity.clone();
        let entity_new_file = entity.clone();
        let entity_refresh = entity.clone();
        let entity_close = entity.clone();
        
        div()
            .id("context-menu-overlay")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("context-menu")
                    .absolute()
                    .left(position.x)
                    .top(position.y)
                    .w(px(200.0))
                    .bg(Theme::BG_ELEVATED)
                    .border_1()
                    .border_color(Theme::BORDER)
                    .rounded(px(6.0))
                    .shadow_lg()
                    .p(px(4.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    // Open (only if single selection)
                    .when(single_selection, |this| {
                        this.child(
                            context_menu_item("Open", "\u{E8E5}", true, move |_ev, _win, cx| {
                                entity_open.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.open_selected(cx);
                                });
                            })
                        )
                        .child(context_menu_separator())
                    })
                    // Cut
                    .child(
                        context_menu_item("Cut", "\u{E8C6}", has_selection, {
                            let entity = entity_cut.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.cut_selected(cx);
                                });
                            }
                        })
                    )
                    // Copy
                    .child(
                        context_menu_item("Copy", "\u{E8C8}", has_selection, {
                            let entity = entity_copy.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.copy_selected(cx);
                                });
                            }
                        })
                    )
                    // Paste
                    .child(
                        context_menu_item("Paste", "\u{E77F}", can_paste, {
                            let entity = entity_paste.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.paste(cx);
                                });
                            }
                        })
                    )
                    .child(context_menu_separator())
                    // Rename (only if single selection)
                    .when(single_selection, |this| {
                        let idx = self.selected_indices.get(0).copied().unwrap_or(0);
                        this.child(
                            context_menu_item("Rename", "\u{E8AC}", true, move |_ev, _win, cx| {
                                entity_rename.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.start_rename(idx, cx);
                                });
                            })
                        )
                    })
                    // Delete
                    .child(
                        context_menu_item("Delete", "\u{E74D}", has_selection, {
                            let entity = entity_delete.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.delete_selected(cx);
                                });
                            }
                        })
                    )
                    .child(context_menu_separator())
                    // New Folder
                    .child(
                        context_menu_item("New Folder", "\u{E8F4}", true, {
                            let entity = entity_new_folder.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.create_new_folder(cx);
                                });
                            }
                        })
                    )
                    // New File
                    .child(
                        context_menu_item("New File", "\u{E7C3}", true, {
                            let entity = entity_new_file.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.create_new_file(cx);
                                });
                            }
                        })
                    )
                    .child(context_menu_separator())
                    // Refresh
                    .child(
                        context_menu_item("Refresh", "\u{E72C}", true, {
                            let entity = entity_refresh.clone();
                            move |_ev, _win, cx| {
                                entity.update(cx, |fm, cx| {
                                    fm.hide_context_menu(cx);
                                    fm.refresh_directory();
                                    cx.notify();
                                });
                            }
                        })
                    )
            )
            .on_mouse_down(MouseButton::Left, move |_ev, _win, cx| {
                entity_close.update(cx, |fm, cx| {
                    fm.hide_context_menu(cx);
                });
            })
    }
}

/// Create a context menu item
pub fn context_menu_item<F>(label: &'static str, icon: &'static str, enabled: bool, on_click: F) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let item = div()
        .id(SharedString::from(format!("ctx-{}", label)))
        .w_full()
        .h(px(28.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(4.0))
        .text_size(px(13.0))
        .child(icon_small(icon))
        .child(label);
    
    if enabled {
        item
            .cursor_pointer()
            .text_color(Theme::TEXT_PRIMARY)
            .hover(|s| s.bg(Theme::BG_TERTIARY))
            .on_click(on_click)
    } else {
        item
            .text_color(Theme::TEXT_DISABLED)
    }
}

/// Create a context menu separator
pub fn context_menu_separator() -> impl IntoElement {
    div()
        .w_full()
        .h(px(1.0))
        .my(px(4.0))
        .bg(Theme::BORDER)
}
