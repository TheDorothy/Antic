// Translation module - handles text translation using local models
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub text: String,
    pub source_lang: Option<String>,
    pub target_lang: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranslationResult {
    pub original: String,
    pub translated: String,
    pub source_lang: String,
    pub target_lang: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StreamChunk {
    pub text: String,
    pub is_final: bool,
}

/// Translate text
#[tauri::command]
pub fn translate(request: TranslationRequest) -> Result<TranslationResult, String> {
    // TODO: Implement actual translation using opus-mt + CTranslate2
    Ok(TranslationResult {
        original: request.text,
        translated: String::new(),
        source_lang: request.source_lang.unwrap_or_else(|| "auto".to_string()),
        target_lang: request.target_lang,
    })
}

/// Translate text with streaming
#[tauri::command]
pub async fn translate_stream(request: TranslationRequest) -> Result<StreamChunk, String> {
    // TODO: Implement streaming translation
    Ok(StreamChunk {
        text: String::new(),
        is_final: true,
    })
}

/// Get supported language pairs
#[tauri::command]
pub fn get_supported_languages() -> Result<Vec<String>, String> {
    // TODO: Return supported languages
    Ok(vec!["en".to_string(), "zh".to_string()])
}
