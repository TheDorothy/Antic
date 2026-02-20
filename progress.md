# Progress

## 2026-02-20

### OCR 模块 Bug 修复

**修复的问题**:
1. **hOCR 解析问题**: 原代码使用双引号查找 `title="`，但 Tesseract 输出使用单引号 `title='`
   - 修复：使用正则表达式统一解析，同时处理单双引号
2. **文本提取问题**: 原代码使用 `find('>')` 找第一个 `>`，应该使用 `rfind` 找最后一个
   - 修复：改用正则表达式直接匹配 ocrx_word 元素
3. **坐标解析问题**: 坐标可能包含分号（如 `64;`），需要过滤
   - 修复：解析时过滤分号和空格
4. **置信度提取**: 原代码查找 `ocr_cinfo`，但实际使用 `x_wconf`
   - 修复：从 `x_wconf` 提取置信度

**依赖更新**:
- 添加 `regex = "1"` crate 用于解析

**测试结果**:
- 文本识别：正常（"Helloworld"）
- 边界框：正确 (x:11, y:32, width:53, height:8)
- 置信度：48%

---

## 2026-02-20

### OCR 模块实现

**已完成**:
- 实现 `recognize_text` 函数：调用系统 Tesseract 进行 OCR 识别
- 实现 `get_ocr_info` 函数：返回 Tesseract 版本信息
- 实现 `parse_hocr` 函数：解析 hOCR 格式输出，提取文本和边界框
- 返回 `OcrResult` 结构：包含 text, confidence, bounding_boxes

**技术方案**:
- 使用系统已安装的 Tesseract (v5.5.0) via 命令行
- 使用 hOCR 输出格式获取位置信息
- 依赖：无 Rust Tesseract 绑定（需要 vcpkg），改用 std::process::Command

**依赖**:
- Tesseract OCR (系统已安装)
- Cargo 依赖: image, thiserror, log, env_logger, regex

**待测试**:
- 识别准确率 >90%
- 首次识别 <500ms
- 边界框位置准确性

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
