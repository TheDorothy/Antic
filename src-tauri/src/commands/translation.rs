// Translation module - handles text translation using local models
use md5;
use serde::{Deserialize, Serialize};

use crate::commands::cache::{get_cached, set_cache};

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
    pub cached: bool, // Indicates if result was from cache
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StreamChunk {
    pub text: String,
    pub is_final: bool,
}

/// Generate cache key from text and target language
fn generate_cache_key(text: &str, target_lang: &str) -> String {
    let input = format!("{}:{}", text, target_lang);
    format!("{:x}", md5::compute(input.as_bytes()))
}

/// Translate text with caching
#[tauri::command]
pub fn translate(request: TranslationRequest) -> Result<TranslationResult, String> {
    let source_lang = request.source_lang.unwrap_or_else(|| "auto".to_string());
    let key = generate_cache_key(&request.text, &request.target_lang);

    // Try to get from cache first
    if let Ok(Some(entry)) = get_cached(key.clone()) {
        return Ok(TranslationResult {
            original: request.text,
            translated: entry.value,
            source_lang,
            target_lang: request.target_lang,
            cached: true,
        });
    }

    // TODO: Implement actual translation using opus-mt + CTranslate2
    // For now, return placeholder
    let translated = String::new();

    // Store in cache
    let _ = set_cache(key, translated.clone());

    Ok(TranslationResult {
        original: request.text,
        translated,
        source_lang,
        target_lang: request.target_lang,
        cached: false,
    })
}

/// Translate text with streaming (also uses cache)
#[tauri::command]
pub async fn translate_stream(request: TranslationRequest) -> Result<StreamChunk, String> {
    let key = generate_cache_key(&request.text, &request.target_lang);

    // Try to get from cache first
    if let Ok(Some(entry)) = get_cached(key.clone()) {
        return Ok(StreamChunk {
            text: entry.value,
            is_final: true,
        });
    }

    // TODO: Implement streaming translation
    let translated = String::new();

    // Store in cache
    let _ = set_cache(key, translated.clone());

    Ok(StreamChunk {
        text: translated,
        is_final: true,
    })
}

/// Get supported language pairs
#[tauri::command]
pub fn get_supported_languages() -> Result<Vec<String>, String> {
    // TODO: Return supported languages
    Ok(vec!["en".to_string(), "zh".to_string()])
}
