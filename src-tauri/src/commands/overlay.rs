// Overlay module - handles translation result overlay display
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OverlayConfig {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub opacity: f32,
    pub always_on_top: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OverlayContent {
    pub text: String,
    pub source_lang: String,
    pub target_lang: String,
}

/// Show translation overlay
#[tauri::command]
pub fn show_overlay(config: OverlayConfig, content: OverlayContent) -> Result<bool, String> {
    // TODO: Implement actual overlay display
    Ok(true)
}

/// Hide overlay
#[tauri::command]
pub fn hide_overlay() -> Result<bool, String> {
    // TODO: Implement overlay hide
    Ok(true)
}

/// Update overlay content
#[tauri::command]
pub fn update_overlay(content: OverlayContent) -> Result<bool, String> {
    // TODO: Implement content update
    Ok(true)
}

/// Check if overlay is visible
#[tauri::command]
pub fn is_overlay_visible() -> Result<bool, String> {
    // TODO: Implement visibility check
    Ok(false)
}

/// Move overlay position
#[tauri::command]
pub fn move_overlay(x: i32, y: i32) -> Result<bool, String> {
    // TODO: Implement position move
    Ok(true)
}
