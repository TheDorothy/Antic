// Global shortcut module - handles Ctrl+Shift+Z hotkey registration
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ShortcutEvent {
    pub key: String,
    pub modifiers: Vec<String>,
}

/// Register global shortcut
#[tauri::command]
pub fn register_shortcut(shortcut: String) -> Result<bool, String> {
    // TODO: Implement actual shortcut registration
    Ok(true)
}

/// Unregister global shortcut
#[tauri::command]
pub fn unregister_shortcut(shortcut: String) -> Result<bool, String> {
    // TODO: Implement actual shortcut unregistration
    Ok(true)
}

/// Check if shortcut is currently registered
#[tauri::command]
pub fn is_shortcut_registered(shortcut: String) -> Result<bool, String> {
    // TODO: Implement actual check
    Ok(false)
}
