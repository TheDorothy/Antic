// OCR module - handles text recognition from images
// Uses system-installed Tesseract via command line
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OcrResult {
    pub text: String,
    pub confidence: f32,
    pub bounding_boxes: Vec<BoundingBox>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BoundingBox {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub text: String,
}

/// Perform OCR on image file using system Tesseract
#[tauri::command]
pub fn recognize_text(image_path: String) -> Result<OcrResult, String> {
    log::info!("Starting OCR for image: {}", image_path);

    // Check if file exists
    let path = Path::new(&image_path);
    if !path.exists() {
        return Err(format!("Image file not found: {}", image_path));
    }

    // Run Tesseract with hocr output to get bounding boxes
    let output = Command::new("tesseract")
        .args([
            &image_path,
            "stdout",
            "-l",
            "eng",
            "--oem",
            "3",
            "hocr",
        ])
        .output()
        .map_err(|e| {
            log::error!("Failed to run tesseract: {}", e);
            format!("Failed to run tesseract: {}", e)
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        log::error!("Tesseract error: {}", stderr);
        return Err(format!("Tesseract error: {}", stderr));
    }

    let hocr_output = String::from_utf8_lossy(&output.stdout);

    // Parse hOCR output to extract text and bounding boxes
    let (text, confidence, bounding_boxes) = parse_hocr(&hocr_output).map_err(|e| {
        log::error!("Failed to parse hOCR output: {}", e);
        format!("Failed to parse hOCR output: {}", e)
    })?;

    let result = OcrResult {
        text,
        confidence,
        bounding_boxes,
    };

    log::info!(
        "OCR completed: {} chars, confidence: {:.1}%",
        result.text.len(),
        result.confidence
    );

    Ok(result)
}

/// Parse hOCR format to extract text, confidence, and bounding boxes
fn parse_hocr(hocr: &str) -> Result<(String, f32, Vec<BoundingBox>), String> {
    let mut text_parts = Vec::new();
    let mut bounding_boxes = Vec::new();
    let mut total_confidence: f32 = 0.0;
    let mut confidence_count = 0;

    // Combine all lines for easier parsing
    let content = hocr;

    // Find all ocrx_word elements - they contain both bbox and text
    // Pattern: <span class='ocrx_word' id='...' title='bbox x0 y0 x1 y1; x_wconf NN'>TEXT</span>
    let word_regex = regex::Regex::new(r#"<span\s+class=['"]ocrx_word['"][^>]*title=['"]([^'"]+)['"][^>]*>([^<]*)</span>"#).unwrap();

    for cap in word_regex.captures_iter(content) {
        let title = &cap[1];
        let text = cap[2].trim();

        if !text.is_empty() && title.starts_with("bbox ") {
            // Split and remove semicolons from coordinates
            let coords: Vec<&str> = title[5..]
                .split(|c| c == ' ' || c == ';')
                .filter(|s| !s.is_empty())
                .collect();

            if coords.len() >= 4 {
                let x0: i32 = coords[0].parse().unwrap_or(0);
                let y0: i32 = coords[1].parse().unwrap_or(0);
                let x1: i32 = coords[2].parse().unwrap_or(0);
                let y1: i32 = coords[3].parse().unwrap_or(0);

                text_parts.push(text.to_string());
                bounding_boxes.push(BoundingBox {
                    x: x0,
                    y: y0,
                    width: x1 - x0,
                    height: y1 - y0,
                    text: text.to_string(),
                });

                // Extract confidence from x_wconf
                if let Some(wconf_pos) = title.find("x_wconf ") {
                    let wconf_str = &title[wconf_pos + 8..];
                    if let Some(end) = wconf_str.find(';').or_else(|| wconf_str.find(' ')) {
                        if let Ok(conf) = wconf_str[..end].parse::<f32>() {
                            total_confidence += conf;
                            confidence_count += 1;
                        }
                    } else if let Ok(conf) = wconf_str.parse::<f32>() {
                        total_confidence += conf;
                        confidence_count += 1;
                    }
                }
            }
        }
    }

    let text = text_parts.join(" ");
    let confidence = if confidence_count > 0 {
        total_confidence / confidence_count as f32
    } else {
        0.0
    };

    Ok((text, confidence, bounding_boxes))
}

/// Get OCR engine info
#[tauri::command]
pub fn get_ocr_info() -> Result<String, String> {
    // Get Tesseract version
    let output = Command::new("tesseract")
        .arg("--version")
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let version = String::from_utf8_lossy(&out.stdout);
            Ok(format!("Tesseract {}", version.lines().next().unwrap_or("unknown")))
        }
        _ => Ok("Tesseract (system installed)".to_string()),
    }
}
