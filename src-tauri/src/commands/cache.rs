// Cache module - handles LRU cache for translations
use lru::LruCache;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::num::NonZero;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_CACHE_SIZE: usize = 10000;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CacheEntry {
    // key is stored in LruCache, not needed here
    pub value: String,
    pub created_at: u64,
    pub access_count: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CacheStats {
    pub size: usize,
    pub hits: u64,
    pub misses: u64,
    pub hit_rate: f64,
}

// Thread-safe cache wrapper
pub struct TranslationCache {
    cache: LruCache<String, CacheEntry>,
    hits: u64,
    misses: u64,
}

impl TranslationCache {
    pub fn new() -> Self {
        Self {
            cache: LruCache::new(NonZero::new(MAX_CACHE_SIZE).unwrap()),
            hits: 0,
            misses: 0,
        }
    }

    pub fn get(&mut self, key: &str) -> Option<CacheEntry> {
        // Check if key exists first
        if self.cache.contains(key) {
            self.hits += 1;
            // get_mut will move the entry to the LRU head and return mutable reference
            let entry = self.cache.get_mut(key).unwrap();
            entry.access_count += 1;
            Some(entry.clone())
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = CacheEntry {
            value,
            created_at,
            access_count: 1,
        };
        self.cache.push(key, entry);
    }

    pub fn clear(&mut self) {
        self.cache.clear();
        self.hits = 0;
        self.misses = 0;
    }

    pub fn stats(&self) -> CacheStats {
        let total = self.hits + self.misses;
        let hit_rate = if total > 0 {
            self.hits as f64 / total as f64
        } else {
            0.0
        };
        CacheStats {
            size: self.cache.len(),
            hits: self.hits,
            misses: self.misses,
            hit_rate,
        }
    }

    pub fn get_all(&self) -> HashMap<String, CacheEntry> {
        self.cache.iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

// Global cache instance using once_cell
static CACHE: Lazy<Mutex<TranslationCache>> = Lazy::new(|| Mutex::new(TranslationCache::new()));

/// Get cached translation
#[tauri::command]
pub fn get_cached(key: String) -> Result<Option<CacheEntry>, String> {
    let mut cache = CACHE.lock().map_err(|e| e.to_string())?;
    Ok(cache.get(&key))
}

/// Set cached translation
#[tauri::command]
pub fn set_cache(key: String, value: String) -> Result<bool, String> {
    let mut cache = CACHE.lock().map_err(|e| e.to_string())?;
    cache.set(key, value);
    Ok(true)
}

/// Clear cache
#[tauri::command]
pub fn clear_cache() -> Result<bool, String> {
    let mut cache = CACHE.lock().map_err(|e| e.to_string())?;
    cache.clear();
    Ok(true)
}

/// Get cache statistics
#[tauri::command]
pub fn get_cache_stats() -> Result<CacheStats, String> {
    let cache = CACHE.lock().map_err(|e| e.to_string())?;
    Ok(cache.stats())
}

/// Get all cache entries
#[tauri::command]
pub fn get_all_cache() -> Result<HashMap<String, CacheEntry>, String> {
    let cache = CACHE.lock().map_err(|e| e.to_string())?;
    Ok(cache.get_all())
}
