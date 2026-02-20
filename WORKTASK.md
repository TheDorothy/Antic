# Worktree Task: feature-cache

## 目标
实现缓存模块 - LRU 翻译缓存

## 验收标准
- [ ] 缓存容量 10000 条
- [ ] 位置无关缓存（MD5 哈希 key）
- [ ] 命中率统计

## 模块接口
参考 `src-tauri/src/commands/cache.rs`

## 开发规范
1. 先读 `constitution.md` 了解完整设计
2. 记录进度到 `progress.md`
3. 完成后提交到 `feature/cache` 分支
