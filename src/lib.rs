use macroquad::prelude::*;
use std::path::{Path, PathBuf};

fn list_directory(path: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
        .map(|items| items.filter_map(|item| item.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    entries.sort_by_key(|p| {
        let is_file = p.is_file();
        (is_file, p.file_name().unwrap_or_default().to_string_lossy().to_lowercase())
    });
    entries
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

#[macroquad::main("My Files")]
async fn main() {
    let mut current = PathBuf::from("/storage/emulated/0");
    let mut entries = list_directory(&current);
    let mut scroll = 0.0_f32;
    let mut message = String::from("Storage access may need to be enabled in Android Settings.");

    loop {
        let sw = screen_width();
        let sh = screen_height();
        clear_background(Color::from_rgba(248, 248, 248, 255));

        // One UI-inspired red header
        draw_rectangle(0.0, 0.0, sw, 76.0, Color::from_rgba(196, 25, 35, 255));
        draw_text("My Files", 20.0, 48.0, 30.0, WHITE);
        draw_text("‹", sw - 48.0, 48.0, 38.0, WHITE);
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx > sw - 70.0 && my < 76.0 {
                if let Some(parent) = current.parent() {
                    current = parent.to_path_buf();
                    entries = list_directory(&current);
                    scroll = 0.0;
                }
            }
        }

        draw_text(&current.display().to_string(), 16.0, 103.0, 15.0, DARKGRAY);
        draw_line(16.0, 116.0, sw - 16.0, 116.0, 1.0, LIGHTGRAY);

        let row_h = 58.0;
        let list_top = 128.0;
        let visible_h = (sh - list_top - 34.0).max(0.0);
        let max_scroll = (entries.len() as f32 * row_h - visible_h).max(0.0);
        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            scroll = (scroll - wheel_y * 28.0).clamp(0.0, max_scroll);
        }

        let start = (scroll / row_h).floor() as usize;
        let end = ((scroll + visible_h) / row_h).ceil() as usize + 1;
        for index in start..end.min(entries.len()) {
            let y = list_top + index as f32 * row_h - scroll;
            let path = &entries[index];
            let is_dir = path.is_dir();
            let icon_color = if is_dir {
                Color::from_rgba(218, 164, 38, 255)
            } else {
                Color::from_rgba(130, 130, 130, 255)
            };
            draw_rectangle(18.0, y + 12.0, 32.0, 27.0, icon_color);
            let name = display_name(path);
            let max_chars = ((sw - 90.0) / 9.0).max(8.0) as usize;
            let shown = if name.chars().count() > max_chars {
                format!("{}…", name.chars().take(max_chars.saturating_sub(1)).collect::<String>())
            } else {
                name
            };
            draw_text(&shown, 62.0, y + 31.0, 19.0, Color::from_rgba(35, 35, 35, 255));
            draw_line(62.0, y + row_h - 1.0, sw - 16.0, y + row_h - 1.0, 1.0, Color::from_rgba(230, 230, 230, 255));

            if is_mouse_button_pressed(MouseButton::Left) {
                let (mx, my) = mouse_position();
                if mx < sw - 8.0 && my >= y && my < y + row_h && is_dir {
                    current = path.clone();
                    entries = list_directory(&current);
                    scroll = 0.0;
                    break;
                }
            }
        }

        if entries.is_empty() {
            let text = if current.exists() { "This folder is empty" } else { "Storage unavailable" };
            draw_text(text, 20.0, list_top + 38.0, 20.0, GRAY);
            draw_text("Grant file access in Android Settings, then reopen the app.", 20.0, list_top + 68.0, 15.0, GRAY);
        }

        draw_rectangle(0.0, sh - 28.0, sw, 28.0, Color::from_rgba(245, 245, 245, 255));
        draw_text(&message, 12.0, sh - 9.0, 11.0, GRAY);

        if is_key_pressed(KeyCode::Backspace) {
            if let Some(parent) = current.parent() {
                current = parent.to_path_buf();
                entries = list_directory(&current);
                scroll = 0.0;
            }
        }

        next_frame().await;
    }
}
