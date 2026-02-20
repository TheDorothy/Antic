# 缓存模块设计方案

**创建日期**: 2026-02-20
**模块**: LRU 翻译缓存

---

## 1. 架构设计

```
┌─────────────────────────────────────────────────────┐
│                   Cache Module                      │
├─────────────────────────────────────────────────────┤
│  ┌───────────────────────────────────────────────┐  │
│  │         LruCache<String, CacheEntry>          │  │
│  │              (容量 10000)                     │  │
│  └───────────────────────────────────────────────┘  │
│                        │                            │
│         ┌──────────────┼──────────────┐            │
│         ▼              ▼              ▼            │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐   │
│  │   hits    │  │  misses    │  │   access   │   │
│  │  counter  │  │  counter   │  │   count    │   │
│  └────────────┘  └────────────┘  └────────────┘   │
└─────────────────────────────────────────────────────┘
```

## 2. 核心数据结构

### CacheEntry
```rust
pub struct CacheEntry {
    pub key: String,        // MD5 哈希作为 key
    pub value: String,     // 翻译结果
    pub created_at: u64,   // 创建时间戳
    pub access_count: u32,  // 访问次数
}
```

### CacheStats
```rust
pub struct CacheStats {
    pub size: usize,      // 当前缓存条目数
    pub hits: u64,       // 命中次数
    pub misses: u64,     // 未命中次数
    pub hit_rate: f64,   // 命中率 (hits / (hits + misses))
}
```

## 3. API 设计

| 命令 | 输入 | 输出 | 说明 |
|------|------|------|------|
| `get_cached` | `key: String` | `Option<CacheEntry>` | 查询缓存，命中时增加 hits 和 access_count |
| `set_cache` | `key: String, value: String` | `bool` | 写入缓存，自动 LRU 淘汰 |
| `clear_cache` | - | `bool` | 清空所有缓存，重置统计 |
| `get_cache_stats` | - | `CacheStats` | 获取命中率统计 |
| `get_all_cache` | - | `HashMap<String, CacheEntry>` | 获取所有缓存条目（调试用） |

## 4. 实现要点

- **LRU 淘汰**: 使用 `lru::LruCache`，容量设为 10000
- **线程安全**: 使用 `std::sync::Mutex` 包装缓存，确保 Tauri 命令线程安全
- **MD5 Key**: 调用方负责生成 MD5 哈希，模块只负责缓存存取
- **统计更新**: 每次 `get_cached` 时更新 hits/misses 和 access_count

## 5. 新增依赖

```toml
# Cargo.toml
lru = "0.12"
```

## 6. 错误处理

- 缓存满时自动淘汰最久未使用的条目
- 所有操作失败时返回 `Err(String)` 描述错误
