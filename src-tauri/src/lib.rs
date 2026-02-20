// Antic - Cross-platform desktop real-time screen area translation tool
// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod commands;

use commands::{
    cache, monitor, ocr, overlay, selection, shorthand, translation,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Auto-register shortcut on startup
            let handle = app.handle().clone();
            if let Err(e) = shorthand::register_shortcut(handle) {
                eprintln!("Failed to register shortcut: {}", e);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Shorthand commands
            shorthand::register_shortcut,
            shorthand::unregister_shortcut,
            shorthand::is_shortcut_registered,
            // Selection commands
            selection::start_selection,
            selection::cancel_selection,
            selection::get_selection,
            selection::capture_selection,
            // OCR commands
            ocr::recognize_text,
            ocr::get_ocr_info,
            // Translation commands
            translation::translate,
            translation::translate_stream,
            translation::get_supported_languages,
            // Cache commands
            cache::get_cached,
            cache::set_cache,
            cache::clear_cache,
            cache::get_cache_stats,
            cache::get_all_cache,
            // Overlay commands
            overlay::show_overlay,
            overlay::hide_overlay,
            overlay::update_overlay,
            overlay::is_overlay_visible,
            overlay::move_overlay,
            // Monitor commands
            monitor::get_monitors,
            monitor::get_primary_monitor,
            monitor::start_monitoring,
            monitor::stop_monitoring,
            monitor::is_monitoring,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
