# Stride Browser 21-Tab Memory Benchmark

Date: 2026-12-24  
Hardware: Intel Core i5-1334U, 16 GB RAM, Intel Iris Xe, Windows 11  
WebView2 Runtime: `159.0.4402.78`  
Executable: `dist\StrideBrowser-21Tabs.exe` (`3,941 KB` / `3.85 MB`)

## 21 Real Websites (20 Discarded + 1 Active `example.com`)

| Metric | 1 Tab (`example.com`) | **21 Tabs (20 Discarded + 1 Active)** | Incremental Cost of 20 Background Tabs |
| --- | ---: | ---: | ---: |
| **Total Processes** | 7 | **7** | **+0** |
| **Renderer Processes** | 1 | **1** | **+0** |
| **Stride Host Private** | 6.7 MB | **7.9 MB** | **+1.2 MB (~0.06 MB/tab!)** |
| **Active Renderer Private** | 21.7 MB | **20.8 MB** | **+0.0 MB** |
| **Shared GPU Private** | 97.2 MB | **97.1 MB** | **+0.0 MB** |
| **Total Process-Tree Private** | **177.2 MB** | **178.0 MB** | **+0.8 MB TOTAL** |
| **Total Process-Tree WS** | 380.8 MB | **397.0 MB** | +16.2 MB |
| **Remaining Procs after `WM_CLOSE`** | — | **0** | Zero orphan leaks |

## Why Total Private Is `178.0 MB` (Not `50–60 MB`)
- **The 20 discarded tabs DO hit your target**: `~0.06 MB` per tab (`+1.2 MB` host delta for all 20!).
- **The active tab renderer IS inside your 20–30 MB target**: `20.8 MB` Private for `example.com`.
- **The fixed WebView2 floor (`~149 MB`)** is Chromium's own shared `gpu-process` (`97.1 MB`), `wv2-browser` (`~30 MB`), and `utility` (`~19 MB`) processes — proven by earlier bare WebView2 tests (`172.6 MB` with zero custom flags).
