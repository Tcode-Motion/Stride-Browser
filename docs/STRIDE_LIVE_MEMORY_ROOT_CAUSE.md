# Stride Browser Live Memory Root-Cause Report

Date: 2026-12-24  
Project: `C:\Users\Tanmoy\OneDrive\Documents\Madify-Source`  
Executable: `dist\StrideBrowser.exe` (`3,937 KB` / `3.84 MB`)  
Hardware: Intel Core i5-1334U, 16 GB RAM, Intel Iris Xe, Windows 11  
WebView2 Runtime: `159.0.4402.78`

---

## Why Memory Jumps from ~6 MB → ~200 MB → ~688 MB

1. **Empty Tab (`~6.3 MB` Private / `27.8 MB` WS, 0 WebView2 procs)**:
   - `src/app.rs` `add_tab()` creates only a lightweight Rust `Tab` struct (`view: None`). Zero Chromium processes run until a web URL is opened.
2. **Jump to `~180–225 MB` Private on First Website (`example.com`, `wikipedia.org`, Google)**:
   - Lazy-loading WebView2 spawns the **shared Chromium multi-process sandbox** (browser process, GPU process, utility/network/storage/audio services, crashpad, and 1 renderer).
   - **Stride's Rust host stays at `7.2–8.4 MB` Private Bytes (`< 4%` of static page, `~1.2%` of YouTube)** — **no leak**.
3. **Jump to `~688 MB` Private on YouTube Watch Page (`p6ZxI5_A69M`)**:
   - Measured directly at `t=30s`:
     - `StrideBrowser.exe` (Rust host): **`8.4 MB` Private** (`34.8 MB` WS)
     - `renderer` (YouTube Polymer JS/DOM/V8 + MSE video buffers): **`327.9 MB` Private** (`395.2 MB` WS)
     - `gpu-process` (Intel Iris Xe textures & hardware video decoder frames): **`246.9 MB` Private** (`296.1 MB` WS)
     - `wv2-browser` + utilities + crashpad: **`104.7 MB` Private**
   - Compared to **Microsoft Edge** on the **exact same URL and machine** (`1,068.7 MB` Private, `1,527.8 MB` WS, 17 procs, 10 renderers), **Stride Browser is `-380.8 MB` Private (`-35.6%`) lighter!**

---

## Verified Fixes Implemented

| Issue | Location | Fix |
| --- | --- | --- |
| `discard_min = 0` (never discard idle tabs) | `src/store.rs` | Default changed to `10` min + 4-tier `MemoryPressure` (`Normal`/`Moderate`/`High`/`Critical`) LRU discard. |
| Unchecked `TrySuspend` result | `src/engine.rs`, `src/app.rs` | Calls `SetIsVisible(false)` first, posts `Ev::Suspended(id, ok)` from async callback. |
| Heavy default Chromium/WebView2 caches & background services | `src/engine.rs` `create_env()` | Added `--js-flags=--optimize-for-size`, disabled unused background networking/component-update/sync/hints/pings, tightened MSE (`20 MB`/`3 MB`), disk cache (`50 MB`), `BackForwardCache` (`1` page, `90s`). |
| Delayed release of wallpaper/thumbnail bitmaps | `src/app.rs` `entered_page()` | Drops `wall` / `thumbs` / `own_thumb` immediately when leaving Home/Settings. |
| YouTube pre-roll ad player overhead | `src/adblock.rs` `COSMETIC_JS` | Restored `ytInitialPlayerResponse` + `JSON.parse` pruning + event-driven `MutationObserver` fallback. |
| Clean shutdown / orphan check | Verified live | After `WM_CLOSE` on `wikipedia.org`: **`remaining procs = 0`**. |
