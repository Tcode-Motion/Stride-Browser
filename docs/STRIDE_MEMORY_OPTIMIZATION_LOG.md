# Stride Browser Memory Optimization Log

Date: 2026-12-24  
Branch: `stride-upgrade-v2`

| Loop | Change Made | Verified Measurement | Outcome |
| --- | --- | --- | --- |
| **Loop 1 (Baseline)** | Initial Stride Browser build w/ `adblock-rust` v0.13.11 | 1 empty tab: `27.8 MB WS` (0 WV2). YouTube (`t=9s`): **`1,213.4 MB WS / 884.0 MB Priv`** (`YT-Renderer = 486.8 MB Priv`). | Identified Chromium renderer & GPU as 84% of total; host was only `8.3 MB Priv`. |
| **Loop 2 (Lifecycle & Discard)** | Explicit `TabState`, 4-tier `MemoryPressure`, `discard_min = 10`, verified `SetIsVisible(false)` + async `TrySuspend` callback | `cargo test`: **44/44 passed**. Empty tabs stay `0` WV2. | Safe automatic suspension & discarding without breaking background audio. |
| **Loop 3 (WebView2 & YouTube Prune)** | `--js-flags=--optimize-for-size`, disabled unused Chromium background services, MSE `20/3 MB`, disk cache `50 MB`, restored `ytInitialPlayerResponse` + `JSON.parse` ad pruning + event-driven `MutationObserver` | YouTube (`t=30s`): **`997.4 MB WS / 687.9 MB Priv`** (`YT-Renderer = 327.9 MB Priv`, `Host = 8.4 MB Priv`), **zero pre-roll ad** in live screenshot. | **-216.0 MB WS / -196.1 MB Private (-22.2%)**. |
| **Loop 4 (Immediate Bitmap Release & Edge Comparison)** | Immediately release `wall` / `thumbs` on `entered_page()`; ran side-by-side Microsoft Edge & graceful-close orphan test | `example.com`: Stride `178.6 MB Priv` vs Edge `459.4 MB Priv` (**-61.1%**). `wikipedia.org`: Stride `212.9 MB Priv` vs Edge `504.0 MB Priv` (**-57.8%**). YouTube: Stride `687.9 MB Priv` vs Edge `1,068.7 MB Priv` (**-35.6%**). After `WM_CLOSE`: **`0` remaining procs**. | **Confirmed zero orphan leaks and 35–61% lower RAM than Microsoft Edge.** |
