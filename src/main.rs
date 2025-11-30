mod app;
mod fs;
mod ui;

use gpui::*;
use app::FileManager;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);
        
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,  // No system titlebar - we draw our own
                window_decorations: Some(WindowDecorations::Client), // Client-side decorations
                ..Default::default()
            },
            |_window, cx| {
                cx.new(|_| FileManager::new())
            },
        )
        .unwrap();
    });
}
