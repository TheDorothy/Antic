// Monitor module - handles real-time screen monitoring
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use tokio::sync::Mutex;
use std::collections::HashMap;
use tauri::Emitter;

/// Monitored region (screen area to watch)
#[derive(Debug, Clone)]
pub struct MonitoredRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[cfg(windows)]
use windows::{
    Win32::Foundation::{BOOL, LPARAM, RECT},
    Win32::Graphics::Gdi::{EnumDisplayMonitors, GetDC, GetDeviceCaps, GetMonitorInfoW, ReleaseDC, HDC, HMONITOR, MONITORINFOEXW, LOGPIXELSX},
    Win32::UI::WindowsAndMessaging::GetSystemMetrics,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub is_primary: bool,
}

/// Monitor state for tracking active monitoring sessions
pub struct MonitorState {
    pub is_active: AtomicBool,
    pub last_hash: Mutex<Option<u64>>,
    pub check_interval_ms: Mutex<u64>,
    pub monitored_region: Mutex<Option<MonitoredRegion>>,
    pub task_handle: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

static MONITOR_STATE: LazyLock<MonitorState> = LazyLock::new(|| MonitorState {
    is_active: AtomicBool::new(false),
    last_hash: Mutex::new(None),
    check_interval_ms: Mutex::new(500),
    monitored_region: Mutex::new(None),
    task_handle: Mutex::new(None),
});

/// Get all monitors
#[tauri::command]
pub fn get_monitors() -> Result<Vec<MonitorInfo>, String> {
    #[cfg(windows)]
    {
        get_monitors_windows()
    }
    #[cfg(not(windows))]
    {
        // Fallback for non-Windows platforms
        Ok(vec![MonitorInfo {
            id: "primary".to_string(),
            name: "Primary".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
            is_primary: true,
        }])
    }
}

/// Get scale factor for a monitor using DPI
#[cfg(windows)]
fn get_monitor_scale_factor(hdc: HDC) -> f32 {
    unsafe {
        if hdc.is_invalid() {
            return 1.0;
        }

        let dpi_x = GetDeviceCaps(hdc, LOGPIXELSX);

        // Standard DPI is 96, scale factor = DPI / 96
        if dpi_x > 0 {
            dpi_x as f32 / 96.0
        } else {
            1.0
        }
    }
}

#[cfg(windows)]
fn get_monitors_windows() -> Result<Vec<MonitorInfo>, String> {
    let mut monitors: Vec<MonitorInfo> = Vec::new();

    // Callback for EnumDisplayMonitors
    unsafe extern "system" fn monitor_enum_callback(
        hmonitor: HMONITOR,
        hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let monitors = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
        let monitors_raw = monitors as *mut Vec<MonitorInfo>;

        // Get monitor info
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;

        let monitor_result = GetMonitorInfoW(hmonitor, &mut info as *mut _ as *mut _);
        if monitor_result.0 != 0 {
            let rect = info.monitorInfo.rcMonitor;

            // Get monitor name
            let name = {
                let sz_device = info.szDevice;
                let device_name = String::from_utf16_lossy(&sz_device[..]);
                device_name.trim_end_matches('\0').to_string()
            };

            let is_primary = (info.monitorInfo.dwFlags & 1) != 0; // MONITORINFOF_PRIMARY

            // Get scale factor from DPI
            let scale_factor = get_monitor_scale_factor(hdc);

            let monitor = MonitorInfo {
                id: name.clone(),
                name: if name.is_empty() { "Monitor".to_string() } else { name },
                x: rect.left,
                y: rect.top,
                width: (rect.right - rect.left) as u32,
                height: (rect.bottom - rect.top) as u32,
                scale_factor,
                is_primary,
            };

            (*monitors_raw).push(monitor);
        }

        BOOL(1) // Continue enumeration
    }

    unsafe {
        let _result = EnumDisplayMonitors(
            None,
            None,
            Some(monitor_enum_callback),
            LPARAM(&mut monitors as *mut _ as isize),
        );
    }

    // Sort: primary monitor first
    monitors.sort_by(|a, b| {
        if a.is_primary { std::cmp::Ordering::Less }
        else if b.is_primary { std::cmp::Ordering::Greater }
        else { a.id.cmp(&b.id) }
    });

    if monitors.is_empty() {
        // Fallback: return primary monitor info using GetSystemMetrics
        let hdc = unsafe { GetDC(None) };
        let scale_factor = get_monitor_scale_factor(hdc);
        let _ = unsafe { ReleaseDC(None, hdc) };

        monitors.push(MonitorInfo {
            id: "primary".to_string(),
            name: "Primary".to_string(),
            x: 0,
            y: 0,
            width: unsafe { GetSystemMetrics(windows::Win32::UI::WindowsAndMessaging::SM_CXSCREEN) } as u32,
            height: unsafe { GetSystemMetrics(windows::Win32::UI::WindowsAndMessaging::SM_CYSCREEN) } as u32,
            scale_factor,
            is_primary: true,
        });
    }

    Ok(monitors)
}

/// Get primary monitor
#[tauri::command]
pub fn get_primary_monitor() -> Result<MonitorInfo, String> {
    let monitors = get_monitors()?;
    monitors
        .into_iter()
        .find(|m| m.is_primary)
        .ok_or_else(|| "No primary monitor found".to_string())
}

/// Simple hash computation for image data
fn compute_simple_hash(image_data: &[u8], width: u32, height: u32) -> u64 {
    // Guard against invalid dimensions
    if width == 0 || height == 0 || image_data.is_empty() {
        return 0;
    }

    let grid_size = 8;
    // Ensure minimum cell size of 1 pixel
    let cell_width = (width as usize / grid_size).max(1);
    let cell_height = (height as usize / grid_size).max(1);

    let mut hash: u64 = 0;
    let mut bit_index = 0;

    for gy in 0..grid_size {
        for gx in 0..grid_size {
            let mut sum: u32 = 0;
            let mut count: u32 = 0;

            let y_start = (gy * cell_height).min(height as usize - 1);
            let y_end = ((gy + 1) * cell_height).min(height as usize);
            let x_start = (gx * cell_width).min(width as usize - 1);
            let x_end = ((gx + 1) * cell_width).min(width as usize);

            for y in y_start..y_end {
                for x in x_start..x_end {
                    let idx = (y * width as usize + x) * 4;
                    if idx + 2 < image_data.len() {
                        sum += (image_data[idx] as u32 + image_data[idx + 1] as u32 + image_data[idx + 2] as u32) / 3;
                        count += 1;
                    }
                }
            }

            let avg = if count > 0 { sum / count } else { 0 };

            if avg > 128 {
                hash |= 1 << bit_index;
            }
            bit_index += 1;
        }
    }

    hash
}

/// Capture screen area and return image data
#[tauri::command]
pub fn capture_screen(x: i32, y: i32, width: u32, height: u32) -> Result<Vec<u8>, String> {
    // Validate parameters
    if width == 0 || height == 0 {
        return Err("Width and height must be greater than 0".to_string());
    }
    if width > 7680 || height > 4320 { // Max 8K resolution
        return Err("Width or height exceeds maximum allowed (7680x4320)".to_string());
    }

    #[cfg(windows)]
    {
        capture_screen_windows(x, y, width, height)
    }
    #[cfg(not(windows))]
    {
        let _ = (x, y, width, height);
        Err("Not implemented for this platform".to_string())
    }
}

#[cfg(windows)]
fn capture_screen_windows(x: i32, y: i32, width: u32, height: u32) -> Result<Vec<u8>, String> {
    unsafe {
        let hdc_screen = GetDC(None);
        if hdc_screen.is_invalid() {
            return Err("Failed to get screen DC".to_string());
        }

        let mut bmi = std::mem::zeroed::<windows::Win32::Graphics::Gdi::BITMAPINFO>();
        bmi.bmiHeader.biSize = std::mem::size_of::<windows::Win32::Graphics::Gdi::BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width as i32;
        bmi.bmiHeader.biHeight = -(height as i32);
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = windows::Win32::Graphics::Gdi::BI_RGB.0;

        let mut bits: Vec<u8> = vec![0; (width * height * 4) as usize];

        let hbitmap = windows::Win32::Graphics::Gdi::CreateCompatibleBitmap(hdc_screen, width as i32, height as i32);
        let hdc_mem = windows::Win32::Graphics::Gdi::CreateCompatibleDC(hdc_screen);

        windows::Win32::Graphics::Gdi::SelectObject(hdc_mem, hbitmap);

        let success = windows::Win32::Graphics::Gdi::BitBlt(
            hdc_mem,
            0,
            0,
            width as i32,
            height as i32,
            hdc_screen,
            x,
            y,
            windows::Win32::Graphics::Gdi::SRCCOPY,
        ).is_ok();

        if success {
            let _ = windows::Win32::Graphics::Gdi::GetDIBits(
                hdc_mem,
                hbitmap,
                0,
                height,
                Some(bits.as_mut_ptr() as *mut _),
                &mut bmi,
                windows::Win32::Graphics::Gdi::DIB_RGB_COLORS,
            );
        }

        let _ = windows::Win32::Graphics::Gdi::DeleteObject(hbitmap);
        let _ = windows::Win32::Graphics::Gdi::DeleteDC(hdc_mem);
        let _ = ReleaseDC(None, hdc_screen);

        if !success {
            return Err("Failed to capture screen".to_string());
        }

        // Convert BGRA to RGBA
        for chunk in bits.chunks_exact_mut(4) {
            chunk.swap(0, 2);
        }

        Ok(bits)
    }
}

/// Check if screen area has changed
#[tauri::command]
pub async fn check_screen_change(x: i32, y: i32, width: u32, height: u32) -> Result<bool, String> {
    let image_data = capture_screen(x, y, width, height)?;
    let current_hash = compute_simple_hash(&image_data, width, height);

    let mut last_hash_guard = MONITOR_STATE.last_hash.lock().await;
    let has_changed = match &*last_hash_guard {
        Some(last_hash) => *last_hash != current_hash,
        None => true,
    };

    *last_hash_guard = Some(current_hash);

    Ok(has_changed)
}

/// Set the region to monitor
#[tauri::command]
pub fn set_monitored_region(x: i32, y: i32, width: u32, height: u32) -> Result<bool, String> {
    // Validate parameters
    if width == 0 || height == 0 {
        return Err("Width and height must be greater than 0".to_string());
    }
    if width > 7680 || height > 4320 {
        return Err("Width or height exceeds maximum allowed (7680x4320)".to_string());
    }

    let region = MonitoredRegion { x, y, width, height };

    // Block the entire runtime to ensure this completes before any monitoring starts
    let mut region_lock = MONITOR_STATE.monitored_region.blocking_lock();
    *region_lock = Some(region);

    log::info!("Monitored region set: {}x{} at ({}, {})", width, height, x, y);
    Ok(true)
}

/// Start monitoring screen changes in background
#[tauri::command]
pub fn start_monitoring(app_handle: tauri::AppHandle) -> Result<bool, String> {
    if MONITOR_STATE.is_active.load(Ordering::SeqCst) {
        return Ok(true);
    }

    // Check if region is set
    let region = {
        let region_lock = MONITOR_STATE.monitored_region.blocking_lock();
        region_lock.clone()
    };

    let Some(region) = region else {
        return Err("Monitored region not set. Call set_monitored_region first.".to_string());
    };

    MONITOR_STATE.is_active.store(true, Ordering::SeqCst);

    // Spawn background monitoring task
    let handle = tokio::spawn(async move {
        log::info!("Background monitoring task started");

        loop {
            // Check if monitoring should stop
            if !MONITOR_STATE.is_active.load(Ordering::SeqCst) {
                log::info!("Background monitoring task stopped");
                break;
            }

            // Capture and check for changes
            let interval = {
                let interval_lock = MONITOR_STATE.check_interval_ms.lock().await;
                *interval_lock
            };

            match capture_screen(region.x, region.y, region.width, region.height) {
                Ok(image_data) => {
                    let current_hash = compute_simple_hash(&image_data, region.width, region.height);

                    let has_changed = {
                        let mut last_hash_guard = MONITOR_STATE.last_hash.lock().await;
                        let changed = match &*last_hash_guard {
                            Some(last_hash) => *last_hash != current_hash,
                            None => true,
                        };
                        *last_hash_guard = Some(current_hash);
                        changed
                    };

                    if has_changed {
                        log::debug!("Screen change detected in monitored region");
                        // Emit event to frontend
                        let _ = app_handle.emit("screen-changed", serde_json::json!({
                            "x": region.x,
                            "y": region.y,
                            "width": region.width,
                            "height": region.height,
                        }));
                    }
                }
                Err(e) => {
                    log::error!("Failed to capture screen during monitoring: {}", e);
                }
            }

            // Wait for the configured interval
            tokio::time::sleep(tokio::time::Duration::from_millis(interval)).await;
        }

        // Clear the task handle when done
        let mut handle_lock = MONITOR_STATE.task_handle.lock().await;
        *handle_lock = None;
    });

    // Store the task handle
    {
        let mut handle_lock = MONITOR_STATE.task_handle.blocking_lock();
        *handle_lock = Some(handle);
    }

    log::info!("Screen monitoring started");
    Ok(true)
}

/// Stop monitoring
#[tauri::command]
pub fn stop_monitoring() -> Result<bool, String> {
    MONITOR_STATE.is_active.store(false, Ordering::SeqCst);

    // Abort the background task if it's running
    {
        let mut handle_lock = MONITOR_STATE.task_handle.blocking_lock();
        if let Some(handle) = handle_lock.take() {
            handle.abort();
        }
    }

    log::info!("Screen monitoring stopped");
    Ok(true)
}

/// Check if monitoring is active
#[tauri::command]
pub fn is_monitoring() -> Result<bool, String> {
    Ok(MONITOR_STATE.is_active.load(Ordering::SeqCst))
}

/// Set monitoring check interval
#[tauri::command]
pub async fn set_check_interval(interval_ms: u64) -> Result<bool, String> {
    // Validate: minimum 50ms, maximum 60 seconds
    if interval_ms < 50 {
        return Err("Interval must be at least 50ms".to_string());
    }
    if interval_ms > 60000 {
        return Err("Interval must not exceed 60000ms (60 seconds)".to_string());
    }

    let mut interval = MONITOR_STATE.check_interval_ms.lock().await;
    *interval = interval_ms;
    Ok(true)
}

/// Get monitoring status info
#[tauri::command]
pub async fn get_monitoring_status() -> Result<HashMap<String, serde_json::Value>, String> {
    let mut status = HashMap::new();
    status.insert("is_active".to_string(), serde_json::json!(MONITOR_STATE.is_active.load(Ordering::SeqCst)));

    let interval = MONITOR_STATE.check_interval_ms.lock().await;
    status.insert("check_interval_ms".to_string(), serde_json::json!(*interval));

    let region = MONITOR_STATE.monitored_region.lock().await;
    if let Some(ref r) = *region {
        status.insert("region".to_string(), serde_json::json!({
            "x": r.x,
            "y": r.y,
            "width": r.width,
            "height": r.height,
        }));
    } else {
        status.insert("region".to_string(), serde_json::Value::Null);
    }

    Ok(status)
}

/// Reset monitoring state (clear hash and stop monitoring)
#[tauri::command]
pub async fn reset_monitoring() -> Result<bool, String> {
    // Stop monitoring first
    MONITOR_STATE.is_active.store(false, Ordering::SeqCst);

    // Clear the hash
    {
        let mut hash_guard = MONITOR_STATE.last_hash.lock().await;
        *hash_guard = None;
    }

    // Abort any running task
    {
        let mut handle_lock = MONITOR_STATE.task_handle.blocking_lock();
        if let Some(handle) = handle_lock.take() {
            handle.abort();
        }
    }

    log::info!("Monitoring state reset");
    Ok(true)
}
