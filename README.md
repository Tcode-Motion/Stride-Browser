<p align="center">
  <img src="assets/icon.png" width="128" alt="Stride Browser Logo">
</p>

<h1 align="center">Stride Browser</h1>

<p align="center">
  <b>Browse Faster. Stay Safer.</b><br>
  A lightweight, privacy-focused Windows browser built with native Rust, Win32 Liquid Glass UI, Brave's <code>adblock-rust</code> engine, and Microsoft WebView2.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--only-blue.svg" alt="License: AGPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6.svg" alt="Platform: Windows 10 | 11">
  <img src="https://img.shields.io/badge/Written%20in-Rust-DEA584.svg" alt="Written in Rust">
  <img src="https://img.shields.io/badge/Engine-WebView2-00A4EF.svg" alt="Engine: WebView2">
  <img src="https://img.shields.io/badge/AdBlock-adblock--rust-FB542B.svg" alt="AdBlock: adblock-rust">
</p>

---

## Overview

**Stride Browser** pairs a compact native **Rust + Win32** shell (~3.7 MB release executable, `lto = "fat"`) with the system's **Microsoft Edge WebView2 Evergreen Runtime** — no Electron, no duplicate bundled Chromium binary.

Empty and discarded tabs consume **zero WebView2 processes**, and Brave's `adblock-rust` filter engine initializes **lazily** only when a real webpage is opened.

## Key Features

- **Liquid Glass UI & Theme System**: Windows 11 DWM Acrylic backdrop with rounded corners, translucent tab strip, New Tab hero, grouped 3-dot browser menu, and 6 themes (*Stride Alpine*, *Solar Ember*, *Polar Aurora*, *Midnight Woven*, *Horizon Sea*, *Deep Nebula*) across Automatic, Dark, Light, and AMOLED modes.
- **Brave-Powered Ad & Tracker Blocking** (`src/adblock.rs`): Integrated single shared `adblock-rust` v0.13 engine with EasyList/uBlock-compatible network filtering, cosmetic CSS rules, YouTube player ad-response pruning, per-site shield toggle, and binary filter caching.
- **Virtualized Tab Lifecycle & Low RAM**:
  - Empty tabs (`stride://home`) never spawn a WebView2 engine.
  - Background tabs suspend via `CoreWebView2.TrySuspendAsync()` and discard under inactivity/memory pressure while preserving URL, title, favicon, and restoration metadata.
  - Compact `480×270` cached home wallpaper surface (bicubic downscale + `HALFTONE` stretch) cuts graphics memory by **86–94%** vs full-window bitmaps.
  - Built-in **Lite YouTube** mode (`Ctrl+Shift+Y`) for lower-RAM playback.
- **Full Browser Experience**:
  - Tab groups, pinning, muting, duplication, vertical auto-expand tabs, burn (self-destructing private) tabs, session restore, and recently closed tabs.
  - Precision Touchpad swipe-back/forward and pinch-to-zoom gestures.
  - Complete Chrome/Brave keyboard shortcuts (`Ctrl+T`, `Ctrl+Shift+T`, `Ctrl+N`, `Ctrl+Shift+W`, `Ctrl+Shift+Delete`, `Ctrl+U`, `F12`/`Ctrl+Shift+I`, `Shift+Esc`, `Ctrl+Shift+Y`, `Ctrl++/-/0`, `Ctrl+Backspace`, and more).
  - Encrypted DNS (DoH), Bookmarks with folders & Netscape HTML import/export, History, Downloads with progress & pause/resume, CRX3 Extensions, Profiles (`--profile=Name`), Reader Mode, Picture-in-Picture, and Page Translation.

## Honest Measured Benchmarks

Measured on **Windows 11 (Intel Core i5-1334U, 16 GB RAM, Intel Iris Xe, WebView2 `159.0.4402.78`)** using real process-tree counters:

| Scenario | Stride Browser | Notes |
|---|---:|---|
| 1 empty tab (`stride://home`) | **3.64 MB** Private WS / **4.36 MB** Private Bytes | 0 WebView2 subprocesses, lazy `adblock-rust` |
| 10 empty tabs | **6.4 MB** Private Bytes | +0.1 MB total for 9 extra tabs |
| 21 tabs (20 discarded + 1 active `example.com`) | **178.0 MB** Private Bytes | Only +0.8 MB vs 1 active tab (Edge: ~459 MB) |
| `wikipedia.org` (1 active tab) | **212.9 MB** Private Bytes | vs Edge: 504.0 MB (**-57.8%**) |
| Lite YouTube embed playback | **260.2 MB** Private Bytes | vs full watch page: 602.3 MB (**-56.8%**) |

> Stride reports real Windows process-tree memory in its live RAM pill and never hides renderer, GPU, or utility processes. See [docs/STRIDE_MEMORY_FORENSIC_AUDIT.md](docs/STRIDE_MEMORY_FORENSIC_AUDIT.md) and [docs/STRIDE_21_TAB_MEMORY_BENCHMARK.md](docs/STRIDE_21_TAB_MEMORY_BENCHMARK.md) for methodology and raw logs.

## Build & Test

Prerequisites: Rust stable (`x86_64-pc-windows-msvc`), Windows SDK, and Microsoft Edge WebView2 Evergreen Runtime. See [BUILD.md](BUILD.md) and [DEPENDENCIES.md](DEPENDENCIES.md).

```powershell
# Run unit tests (46 tests)
cargo test -p stride-browser

# Build release executable
cargo build --release -p stride-browser

# Build full distribution artifacts (exe, setup, portable zip)
.\build.ps1 -Test
```

Release artifacts are written to `dist\`:
- `StrideBrowser.exe` — main native browser executable (**3,709 KB**)
- `StrideBrowser-Setup.exe` — per-user installer/uninstaller
- `StrideBrowser-Portable.zip` — portable edition

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — system and module overview
- [FEATURES.md](FEATURES.md) — feature inventory & compatibility notes
- [BUILD.md](BUILD.md) — build & packaging guide
- [DEPENDENCIES.md](DEPENDENCIES.md) — toolchain & SDK versions
- [SECURITY.md](SECURITY.md) & [PRIVACY.md](PRIVACY.md) — security model & privacy guarantees
- [CHANGELOG.md](CHANGELOG.md) — release history

## Sponsor & Support

If you find Stride Browser useful and want to support ongoing development:

<p>
  <a href="https://paypal.me/TanmoyMajumder27">
    <img src="https://img.shields.io/badge/Donate-PayPal-00457C.svg?logo=paypal&logoColor=white" alt="Donate via PayPal">
  </a>
</p>

## License & Attribution

**Stride Browser** is licensed under the **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)**. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

- Derived from [Madify-Source](https://github.com/madriztra/Madify-Source) v1.2.0 (`© 2026 madriztra`), whose original MIT License notice is preserved in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
- Ad-blocking engine powered by [brave/adblock-rust](https://github.com/brave/adblock-rust) (MPL-2.0).
- Web rendering uses the **Microsoft Edge WebView2 Evergreen Runtime** (`© Microsoft Corporation`), governed by Microsoft's terms.
