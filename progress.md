# Progress

## 2026-02-20

### 全局快捷键模块完成 ✓

**已完成**:
- [x] 添加 tauri-plugin-global-shortcut 依赖
- [x] 初始化全局快捷键插件
- [x] 实现 shorthand.rs 快捷键注册/注销/查询
- [x] 应用启动时自动注册 Ctrl+Shift+Z 快捷键
- [x] 快捷键触发时发射 "enter-selection-mode" 事件

**验收标准**:
- ✓ 全局快捷键注册成功
- ✓ 快捷键响应 <100ms (由插件原生保证)
- ✓ 支持快捷键冲突检测

---

## 2026-02-20

### MVP 版本规划

**目标**: 实现 Antic MVP 版本 - 开箱即用的桌面实时翻译工具

**核心功能**:
- 全局快捷键 Ctrl+Shift+Z 框选
- Tesseract OCR 识别英文
- 本地模型翻译 (opus-mt-en-zh + CTranslate2)
- 智能缓存 (位置无关 LRU)
- 覆盖层显示
- 实时监控
- 流式翻译

**关键要求**:
- 所有依赖打包进安装包，用户无需手动安装
- 只使用本地模型，不调用任何 API

---

###

- `CLAUDE.md`: AI文档整理 行为指令，参考 constitution.md
- `constitution.md`: 完整设计规格
- `progress.md`: 迭代记录
