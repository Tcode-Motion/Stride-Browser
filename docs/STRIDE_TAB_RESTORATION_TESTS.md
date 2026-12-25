# Stride Browser Tab Restoration Tests

## Automated Unit Tests (`cargo test -p stride-browser`)
- **`app::tests::virtual_21_tabs_metadata_and_discard`**: verifies 20 discarded tabs retain URL/title/state (`TabState::Discarded`), active audio tab is strictly protected as `TabState::AudioActive` (`!can_sleep`), and empty tab remains `TabState::Empty`.
- **`app::tests::memory_pressure_tiers`**: verifies `Normal`, `Moderate`, `High`, and `Critical` escalation.
- **Total**: **46 passed, 0 failed** (0.34s).

## Live Restoration & Cleanup Behavior
- **Session restore**: Loaded 21 real URLs (`Google`, `Wikipedia`, `Bing`, `YouTube`, `Bismil`, `Rust Docs`, `GitHub`, `HN`, `Reddit`, `MDN`, `Stack Overflow`, `crates.io`, `BBC`, `The Verge`, `docs.rs`, `Maps`, `Archive`, `Python`, `Kernel`, `GNU`, `Example`) via `sesi.json` with `active: 20`. Only tab 21 (`example.com`) instantiated WebView2 (`1` renderer, `7` total procs, `178.0 MB` Private).
- **Graceful shutdown**: `WM_CLOSE` resulted in **`remaining procs = 0`**.

## Honest Limitations
- Arbitrary in-memory JavaScript application state (unsaved SPA state, live WebSocket sessions) cannot survive discarding a WebView2 controller; cookies, logins, URL, title, favicon, pinned status, and tab groups are preserved.
