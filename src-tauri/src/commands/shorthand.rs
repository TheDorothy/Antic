use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

/// Create the default shortcut (Ctrl+Shift+Z)
fn default_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyZ)
}

#[derive(Clone, serde::Serialize)]
struct ShortcutEvent {
    action: String,
}

/// Register global shortcut (Ctrl+Shift+Z)
#[tauri::command]
pub fn register_shortcut(app: AppHandle) -> Result<bool, String> {
    let shortcut = default_shortcut();

    // Check if already registered
    if app.global_shortcut().is_registered(shortcut) {
        return Ok(false); // Already registered, nothing to do
    }

    // Register the shortcut
    app.global_shortcut().on_shortcut(shortcut, move |app, _shortcut, _event| {
        // Emit event to frontend
        if let Err(e) = app.emit("enter-selection-mode", ShortcutEvent {
            action: "enter".to_string(),
        }) {
            eprintln!("Failed to emit shortcut event: {}", e);
        }
    }).map_err(|e| e.to_string())?;

    Ok(true)
}

/// Unregister global shortcut
#[tauri::command]
pub fn unregister_shortcut(app: AppHandle) -> Result<bool, String> {
    let shortcut = default_shortcut();
    app.global_shortcut().unregister(shortcut).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Check if shortcut is currently registered
#[tauri::command]
pub fn is_shortcut_registered(app: AppHandle) -> Result<bool, String> {
    Ok(app.global_shortcut().is_registered(default_shortcut()))
}
