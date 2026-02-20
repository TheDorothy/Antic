# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

---

## Project Overview

**Antic** - A cross-platform desktop real-time screen area translation tool built with Tauri.

### Core Features
- **Simple operation**: Press Ctrl+Shift+Z to enter selection mode, drag to select any screen area
- **Fast translation**: <500ms for first translation, <200ms with cache hit
- **Non-intrusive**: Uses overlay rendering - does not modify original software
- **Universal compatibility**: Works with any desktop application
- **Offline**: Uses local models only (no API)

### User Flow
1. Press `Ctrl+Shift+Z` → Enter selection mode
2. Drag mouse to select area → Shows selection rectangle
3. Release mouse → Auto-capture → OCR → Translate → Display overlay
4. Click anywhere or press `Esc` → Dismiss translation

---

## Technical Stack

| Component | Technology |
|-----------|------------|
| Desktop Framework | Tauri (Rust + WebView) |
| OCR | Tesseract (bundled in installer) |
| Translation | opus-mt-en-zh + CTranslate2 (bundled in installer) |
| Screenshot | Windows GDI |
| Rendering | Rust window overlay (transparent) |
| Frontend | HTML/CSS/JS in Tauri WebView |

### Performance Targets
- First translation: ~500ms
- Cache hit: ~200ms
- Memory: <200MB
- Package size: <30MB

---

## Key Instructions

1. **Always reference `constitution.md`** for detailed design specifications, architecture, and feature requirements
2. **Document progress in `progress.md`** - Record every iteration's goals, completed work, current status, and lessons learned to avoid repeating mistakes
3. **Git commit regularly** - Commit with meaningful messages including commit ID (e.g., `git commit -m "Add OCR module #abc123"`). Reference this repo: https://github.com/TheDorothy/Antic
4. **All dependencies must be bundled** - Tesseract, translation models, etc. must be packaged in the installer, no manual installation required
5. **Translation uses local model only** - no API calls
6. **Smart cache** - LRU cache (10000 entries), position-agnostic, key = MD5 hash of text
7. **Streaming translation** - split by sentence, translate and render progressively

---

## Acceptance Criteria

- [ ] Ctrl+Shift+Z global shortcut works
- [ ] Mouse selection is responsive
- [ ] First translation <1s
- [ ] Cache hit <300ms
- [ ] Translation overlays correctly on original text
- [ ] Does not interfere with other software
- [ ] UI is clean and non-intrusive
