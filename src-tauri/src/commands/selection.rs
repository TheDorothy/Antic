// Selection module - handles screen area selection for screenshot
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SelectionRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SelectionResult {
    pub rect: SelectionRect,
    pub image_path: String,
}

/// Start selection mode
#[tauri::command]
pub fn start_selection() -> Result<bool, String> {
    // TODO: Implement selection mode start
    Ok(true)
}

/// Cancel current selection
#[tauri::command]
pub fn cancel_selection() -> Result<bool, String> {
    // TODO: Implement selection cancel
    Ok(true)
}

/// Get current selection rectangle
#[tauri::command]
pub fn get_selection() -> Result<Option<SelectionRect>, String> {
    // TODO: Implement get selection
    Ok(None)
}

/// Capture selected area
#[tauri::command]
pub fn capture_selection(rect: SelectionRect) -> Result<SelectionResult, String> {
    // TODO: Implement actual capture
    Ok(SelectionResult {
        rect,
        image_path: String::new(),
    })
}
