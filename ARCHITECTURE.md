# Architecture

Stride Browser preserves the lightweight native **Rust + Win32 + Microsoft WebView2** architecture:

- **`src/main.rs`** — Win32 entry point, DPI awareness, single-instance mutex, window classes (`StrideBrowserWindow`, `StrideSuggestions`, `StrideMenu`, `StrideExtension`), keyboard shortcuts including `Ctrl+Backspace` word deletion.
- **`src/app.rs`** — Central state container (`App`), thread-safe event queue (`Ev`), tab/group/session/profile lifecycle, internal URL routing (`stride://` with backward-compatible `madify://` aliases).
- **`src/ui.rs`** — Custom GDI+ rendered UI: tabs, toolbar, address bar, New Tab page, Settings, Bookmarks, History, Downloads, Memory meter, Extensions, About.
- **`src/engine.rs`** — Microsoft WebView2 COM integration (`ICoreWebView2*`), request interception wired to `adblock::FilterEngine`, DoH `Local State` config, autoplay policy, DevTools protocol helpers, Reader mode, PiP, process-tree memory reporting.
- **`src/adblock.rs`** — Zero-dependency layered Stride Shield: categorized O(labels) `HashSet` domain matcher (ads/trackers/malware), third-party check, custom rules/allowlist, per-site pause (`adblock.json`), separated CSS-only cosmetic hiding (`COSMETIC_JS`).
- **`src/store.rs`** — Atomic JSON persistence (`load`/`save` with `.rusak` backup), `Settings`, `Bookmark`, `Visit`, `Session`, DPAPI `protect`/`unprotect`, URL resolver.
- **`src/dl.rs`** — Download manager with real byte-rate tracking, pause/resume/cancel, `Zone.Identifier` marking, graceful shutdown guard (`dl_guard`).
- **`src/crx.rs` / `src/ext.rs`** — CRX3 extension unpacking, manifest handling, popup windows, developer reload.
- **`src/shell.rs`** — Windows default browser registration (`StrideBrowserHTML`), Netscape HTML bookmark import/export, Chromium bookmark & SQLite (`winsqlite3.dll`) history import.
- **`src/lang.rs`** — 5-language dictionary (`assets/lang.txt`) with compile-time inclusion and unit-tested key/placeholder completeness.
- **`src/translate.rs`** — Page translation & quick selection lookup.
- **`src/inspeksi.rs`** — DevTools window theming.
- **`src/update.rs`** — Optional GitHub release checker with SHA-256 verification.
- **`setup/`** — Self-drawn single-exe per-user installer and uninstaller (`StrideBrowser-Setup.exe`).
