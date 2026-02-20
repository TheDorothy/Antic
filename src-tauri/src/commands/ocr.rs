// OCR module - handles text recognition from images
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OcrResult {
    pub text: String,
    pub confidence: f32,
    pub bounding_boxes: Vec<BoundingBox>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub text: String,
}

/// Perform OCR on image file
#[tauri::command]
pub fn recognize_text(image_path: String) -> Result<OcrResult, String> {
    // TODO: Implement actual OCR using Tesseract
    Ok(OcrResult {
        text: String::new(),
        confidence: 0.0,
        bounding_boxes: vec![],
    })
}

/// Get OCR engine info
#[tauri::command]
pub fn get_ocr_info() -> Result<String, String> {
    // TODO: Return Tesseract version/info
    Ok("Tesseract 5.x".to_string())
}
