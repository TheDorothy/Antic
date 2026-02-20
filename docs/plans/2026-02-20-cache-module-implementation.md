# LRU 缓存模块实现计划

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 实现 LRU 翻译缓存模块，支持位置无关缓存（MD5 key）、命中率统计、容量 10000 条

**Architecture:** 使用 `lru` crate 实现 LRU 缓存，配合 `Mutex` 保证线程安全

**Tech Stack:** Rust, Tauri, lru 0.12

---

### Task 1: 添加依赖

**Files:**
- Modify: `src-tauri/Cargo.toml`

**Step 1: 添加 lru 依赖**

修改 `src-tauri/Cargo.toml` 的 `[dependencies]` 部分：

```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-opener = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
lru = "0.12"
```

**Step 2: 验证依赖**

Run: `cd src-tauri && cargo check`
Expected: 依赖解析成功，无错误

---

### Task 2: 实现缓存模块核心结构

**Files:**
- Modify: `src-tauri/src/commands/cache.rs`

**Step 1: 添加缓存模块代码**

将 `src-tauri/src/commands/cache.rs` 替换为完整实现：

```rust
// Cache module - handles LRU cache for translations
use lru::LruCache;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_CACHE_SIZE: usize = 10000;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CacheEntry {
    pub key: String,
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
            cache: LruCache::new(MAX_CACHE_SIZE),
            hits: 0,
            misses: 0,
        }
    }

    pub fn get(&mut self, key: &str) -> Option<CacheEntry> {
        if let Some(entry) = self.cache.get(key) {
            self.hits += 1;
            // Update access count
            let mut entry = entry.clone();
            entry.access_count += 1;
            self.cache.push(key.to_string(), entry.clone());
            Some(entry)
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let entry = CacheEntry {
            key: key.clone(),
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

// Global cache instance
lazy_static::lazy_static! {
    static ref CACHE: Mutex<TranslationCache> = Mutex::new(TranslationCache::new());
}

// Since we don't have lazy_static, use once_cell
use once_cell::sync::Lazy;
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
```

**Step 2: 添加 once_cell 依赖**

修改 `src-tauri/Cargo.toml`：

```toml
lru = "0.12"
once_cell = "1.19"
```

**Step 3: 修复代码中的问题**

注意到上面的代码有问题：定义了两次 `CACHE`。需要修正为只使用 `once_cell`：

```rust
// 正确的代码
use once_cell::sync::Lazy;
use std::sync::Mutex;

static CACHE: Lazy<Mutex<TranslationCache>> = Lazy::new(|| Mutex::new(TranslationCache::new()));
```

Run: `cd src-tauri && cargo check`
Expected: 编译成功

---

### Task 3: 验证编译

**Files:**
- Modify: `src-tauri/src/commands/cache.rs`

**Step 1: 验证编译**

Run: `cd src-tauri && cargo check`
Expected: 编译成功，无警告

**Step 2: 运行 Tauri 开发模式（可选）**

Run: `cd src-tauri && cargo tauri dev`
Expected: 应用启动成功

---

### Task 4: 提交代码

**Step 1: 提交更改**

```bash
git add src-tauri/Cargo.toml src-tauri/src/commands/cache.rs docs/plans/2026-02-20-cache-module-design.md
git commit -m "feat: 实现 LRU 翻译缓存模块

- 使用 lru crate 实现 LRU 缓存，容量 10000 条
- 支持位置无关缓存（MD5 key）
- 添加命中率统计 (hits/misses/hit_rate)
- 使用 once_cell 保证线程安全
- 实现 get_cached, set_cache, clear_cache, get_cache_stats, get_all_cache 接口"
```

---

## 实现完成检查清单

- [ ] 缓存容量 10000 条
- [ ] 位置无关缓存（MD5 哈希 key）
- [ ] 命中率统计 (hits, misses, hit_rate)
- [ ] 编译通过
- [ ] 已提交到 feature/cache 分支
