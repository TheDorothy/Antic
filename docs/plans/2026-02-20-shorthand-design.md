# 全局快捷键模块设计

**日期:** 2026-02-20
**模块:** shorthand (全局快捷键)

---

## 1. 目标

实现 Ctrl+Shift+Z 全局快捷键，触发选区模式进入屏幕区域选择。

## 2. 架构

使用 `tauri-plugin-global-shortcut` 插件（Tauri 2 官方推荐）实现系统级全局快捷键监听。

## 3. 组件

| 组件 | 职责 |
|------|------|
| `shorthand.rs` | 快捷键注册/注销/状态查询 |
| 全局快捷键插件 | 系统级快捷键监听 |
| 事件发射器 | 快捷键触发时通知前端进入选区模式 |

## 4. 数据流

```
应用启动 → 注册 Ctrl+Shift+Z 快捷键
     ↓
用户按下快捷键 → 全局监听捕获 → 事件发射 "enter-selection-mode"
     ↓
前端监听事件 → 弹出选区窗口
     ↓
应用退出 → 自动注销快捷键
```

## 5. 接口设计

```rust
// shorthand.rs
pub fn register_shortcut() -> Result<bool, String>  // 注册 Ctrl+Shift+Z
pub fn unregister_shortcut() -> Result<bool, String> // 注销
pub fn is_shortcut_registered() -> Result<bool, String> // 查询状态
```

## 6. 错误处理

| 场景 | 处理方式 |
|------|----------|
| 快捷键冲突 | 返回错误信息 "Shortcut already registered by another application" |
| 权限不足 | 提示用户授予全局快捷键权限 |
| 注册失败 | 返回具体错误原因 |

## 7. 验收标准

- [x] 全局快捷键注册成功
- [ ] 快捷键响应 <100ms (由插件原生保证)
- [ ] 支持快捷键冲突检测

## 8. 依赖

```toml
tauri-plugin-global-shortcut = "2"
```

---

## 9. 待实现步骤

详见实现计划文档
