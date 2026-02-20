# 全局快捷键模块实现计划

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 实现 Ctrl+Shift+Z 全局快捷键模块，触发选区模式进入屏幕区域选择

**Architecture:** 使用 tauri-plugin-global-shortcut 插件实现系统级全局快捷键监听，通过事件发射机制通知前端

**Tech Stack:** Rust, Tauri 2, tauri-plugin-global-shortcut

---

## Task 1: 添加全局快捷键插件依赖

**Files:**
- Modify: `src-tauri/Cargo.toml:20-26`

**Step 1: 添加插件依赖**

在 Cargo.toml 的 [dependencies] 段添加：

```toml
tauri-plugin-global-shortcut = "2"
```

**Step 2: 验证依赖可用**

Run: `cd src-tauri && cargo fetch`
Expected: 下载插件依赖成功

**Step 3: 提交变更**

```bash
git add src-tauri/Cargo.toml
git commit -m "feat(shorthand): add global-shortcut plugin dependency"
```

---

## Task 2: 在 lib.rs 中初始化全局快捷键插件

**Files:**
- Modify: `src-tauri/src/lib.rs:1-52`

**Step 1: 添加插件初始化**

在 lib.rs 中添加全局快捷键插件的初始化：

```rust
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // ... rest of code
}
```

**Step 2: 验证编译**

Run: `cd src-tauri && cargo check`
Expected: 编译成功，无错误

**Step 3: 提交变更**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat(shorthand): initialize global-shortcut plugin"
```

---

## Task 3: 实现 shorthand.rs 快捷键注册功能

**Files:**
- Modify: `src-tauri/src/commands/shorthand.rs:1-30`

**Step 1: 重写 shorthand.rs 实现**

将现有的存根实现替换为完整实现：

```rust
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

const DEFAULT_SHORTCUT: Shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyZ);

#[derive(Clone, serde::Serialize)]
struct ShortcutEvent {
    action: String,
}

/// Register global shortcut (Ctrl+Shift+Z)
#[tauri::command]
pub fn register_shortcut(app: AppHandle) -> Result<bool, String> {
    let shortcut = DEFAULT_SHORTCUT;

    // Check if already registered
    if app.global_shortcut().is_registered(shortcut) {
        return Ok(true);
    }

    // Register the shortcut
    app.global_shortcut().on_shortcut(shortcut, move |app, _shortcut, _event| {
        // Emit event to frontend
        let _ = app.emit("enter-selection-mode", ShortcutEvent {
            action: "enter".to_string(),
        });
    }).map_err(|e| e.to_string())?;

    Ok(true)
}

/// Unregister global shortcut
#[tauri::command]
pub fn unregister_shortcut(app: AppHandle) -> Result<bool, String> {
    let shortcut = DEFAULT_SHORTCUT;
    app.global_shortcut().unregister(shortcut).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Check if shortcut is currently registered
#[tauri::command]
pub fn is_shortcut_registered(app: AppHandle) -> Result<bool, String> {
    Ok(app.global_shortcut().is_registered(DEFAULT_SHORTCUT))
}
```

**Step 2: 验证编译**

Run: `cd src-tauri && cargo check`
Expected: 编译成功，无错误

**Step 3: 提交变更**

```bash
git add src-tauri/src/commands/shorthand.rs
git commit -m "feat(shorthand): implement shortcut registration"
```

---

## Task 4: 添加应用启动时自动注册快捷键

**Files:**
- Modify: `src-tauri/src/lib.rs:1-60`

**Step 1: 在 run 函数中添加自动注册**

在应用启动后自动注册快捷键：

```rust
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Auto-register shortcut on startup
            let handle = app.handle().clone();
            if let Err(e) = shorthand::register_shortcut(handle) {
                eprintln!("Failed to register shortcut: {}", e);
            }
            Ok(())
        })
        // ... rest
}
```

**Step 2: 验证编译**

Run: `cd src-tauri && cargo check`
Expected: 编译成功

**Step 3: 提交变更**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat(shorthand): auto-register shortcut on startup"
```

---

## Task 5: 手动验证功能

**验证步骤:**

1. 构建项目
   ```bash
   cd src-tauri && cargo build --release
   ```

2. 运行应用
   ```bash
   cd src-tauri && cargo run
   ```

3. 测试快捷键
   - 在任意应用中按下 Ctrl+Shift+Z
   - 验证应用能捕获到快捷键并发出 "enter-selection-mode" 事件

4. 检查冲突
   - 尝试注册被其他应用占用的快捷键
   - 验证返回正确的错误信息

---

## Task 6: 更新进度文档

**Files:**
- Modify: `progress.md`

**Step 1: 记录完成状态**

在 progress.md 中记录已完成的工作。

**Step 2: 提交**

```bash
git add progress.md
git commit -m "docs: update progress"
```
