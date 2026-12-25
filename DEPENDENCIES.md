# Development Dependencies

Verified on the local build machine:

| Tool | Verified Version / Path | Required For |
| --- | --- | --- |
| Rust (`rustc`) | `1.96.0 (ac68faa20 2026-05-25)` | Compiling Rust workspace |
| Cargo | `1.96.0 (30a34c682 2026-05-25)` | Package & build orchestration |
| Rust Target | `x86_64-pc-windows-msvc` | 64-bit Windows binary |
| Windows SDK | `10.0.26100.0` (`rc.exe`, `makeappx.exe`, `makepri.exe`) | PE resources & MSIX packaging |
| WebView2 Evergreen Runtime | `159.0.4402.78` | Runtime web rendering & testing |
| PowerShell | `5.1.26100.10248` | Build & asset generation scripts |
| Git | `2.55.0.windows.3` | Version control & checkpoints |
| GitHub CLI (`gh`) | `2.98.0 (2026-08-20)` | Upstream PR/issue inspection |

## Cargo Crates (`Cargo.toml`)

- `serde` (`1`, derive) — MIT / Apache-2.0
- `serde_json` (`1`) — MIT / Apache-2.0
- `webview2-com` (`0.39`) — MIT
- `windows` (`0.62`) — MIT / Apache-2.0
- `winresource` (`0.1`, build-dependency) — MIT

No new external crates were added for Stride Shield (`src/adblock.rs`), preserving the < 2 MB executable target and fast reproducible builds.
