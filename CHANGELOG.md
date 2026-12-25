# Changelog

## Stride Browser 1.0.0 (2026-12-25)

Licensed under the **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)**. Portions derived from `madriztra/Madify-Source` v1.2.0 retain their preserved MIT License notice in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and [NOTICE](NOTICE).

### Added
- **`src/adblock.rs` (Stride Shield)**: Zero-dependency layered ad, tracker, and malware/cryptominer blocker with O(labels) `HashSet` matching, third-party checks, custom block/allow rules, per-site Shield pause (`adblock.json`), filter-text loader, and separated CSS-only cosmetic filtering (`COSMETIC_JS`).
- **Autoplay policy support** (`Settings::block_autoplay`, `--autoplay-policy=user-gesture-required`).
- **Download settings fields** (`ask_download_dir`, `download_dir`) in `Settings`.
- **Supplied Stride Browser logo** integrated via reproducible `assets/make-stride-assets.ps1` (`icon.png`, `logo.png`, multi-res `stride.ico`, and MSIX assets).
- **Documentation suite**: `BUILD.md`, `FEATURES.md`, `ARCHITECTURE.md`, `DEPENDENCIES.md`, `SECURITY.md`, `PRIVACY.md`, `THIRD_PARTY_LICENSES.md`, `CHANGELOG.md`.

### Fixed
- **Ctrl+Backspace in address bar** (upstream Issue #35): deletes the previous word instead of inserting a Win32 `EDIT` control DEL (`0x7F`) box character.
- **Fragile YouTube ad loop**: replaced `setInterval(skip, 250)` seeking loop with restrained CSS-only cosmetic hiding and safe JSON response scrubbing so media playback is never disrupted.

### Changed
- Rebranded application identity to **Stride Browser** (`stride://` internal URLs with legacy `madify://` aliases, `StrideBrowser.exe`, `StrideBrowser-Setup.exe`, `StrideBrowser-Portable.zip`, `StrideBrowserHTML` ProgID, `STRIDE_DATA` env var, updated PE metadata, MSIX manifest, and 5-language translation display strings).
- Updated default theme palette (`THEMES[0]`) to Stride cyan-blue (`#00B4FF`) and violet (`#7B3CFF`).
