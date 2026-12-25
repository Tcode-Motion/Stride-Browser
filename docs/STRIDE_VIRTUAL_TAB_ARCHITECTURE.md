# Stride Browser Virtual Tab Architecture

## Design Overview

Stride Browser uses a **virtualized tab metadata layer** decoupled from Microsoft WebView2 controllers:

- **Lightweight `Tab` struct (`src/app.rs`)**: holds only `id`, `page`, `url`, `title`, `icon`, `pinned`, `group`, `seen`, `audio`, `pip`, `downloads`, and `view: Option<View>`.
- **Single shared `CoreWebView2Environment`**: reused across all web tabs.
- **Lazy initialization**: `ensure_view(i)` creates a WebView2 controller **only** when the user selects a `Page::Web` tab whose `view` is `None`.
- **Explicit lifecycle (`TabState`)**: `Empty` → `Active` → `Background` → `Sleeping` (verified `SetIsVisible(false)` + async `TrySuspend`) → `Discarded` (`t.discard()` drops `ICoreWebView2Controller`) → `Restoring` → `Active`.
- **Manual discard**: `Cmd::DiscardInactive` (`⋮` menu → **"Discard inactive tabs (free RAM)"**) immediately discards all eligible inactive tabs while protecting `Active`, `AudioActive`, PiP, pinned, downloading, loading, and `awake`-allowlisted tabs.
- **Automatic discard**: `Settings::default().discard_min = 10` minutes + 4-tier `MemoryPressure` (`Normal`, `Moderate`, `High`, `Critical`).
