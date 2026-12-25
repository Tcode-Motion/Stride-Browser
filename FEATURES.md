# Features & Limitations

## Supported Features

- **Core Browsing**: multiple tabs, close/reopen, duplicate, reorder, pin, mute, tab groups, vertical tabs (with slim/auto-expand), tab sleep & memory limit, session restore, burn tabs (timed private tabs), back/forward/reload/stop, homepage, 5 search engines, URL/bookmark/history suggestions, `Ctrl+Backspace` word deletion fix, crash recovery.
- **Bookmarks**: add/remove, folders, Netscape HTML import & export, Chromium bookmark import, bookmark bar (always or new-tab only).
- **History**: search, clear browsing history, Chromium `winsqlite3.dll` history import, private mode exclusion.
- **Downloads**: live progress/speed/ETA, pause/resume/cancel, open file, reveal in Explorer, `Zone.Identifier` internet-zone tagging, `unduhan.json` persistence.
- **Profiles**: isolated profile folders via `--profile=<name>` and portable `data\` folder mode.
- **Extensions**: CRX3 download & unpack, enable/disable, remove, toolbar pin, developer reload.
- **Ad & Tracker Blocking (Stride Shield)**: categorized domain matching (ads, trackers, malware/cryptominers), third-party request check, custom block/allow rules, per-site pause (`adblock.json`), separated CSS-only cosmetic hiding, live blocked counters in Settings → Privacy.
- **Privacy & Security**: DoH encrypted DNS (7 presets + custom URL), strict TLS/certificate validation, DPAPI-encrypted Google OAuth tokens, DevTools theming, optional autoplay blocking (`Settings::block_autoplay`).
- **Utilities**: Reader mode, Picture-in-Picture, built-in page translator & quick selection lookup, 12 themes, custom wallpapers, dark/light/AMOLED modes, 5 interface languages (`en`, `id`, `es`, `zh`, `ar`), default browser registration.

## Known Limitations (Honest Disclosure)

- **WebView2 Ad Blocking**: WebView2 does not expose Chromium's `declarativeNetRequest` or full `webRequestBlocking` APIs. Network filtering uses `AddWebResourceRequestedFilter` + `WebResourceRequested`.
- **Chrome Web Store Extensions**: Full Chrome Web Store compatibility (e.g., all private Chrome APIs, automatic store updates) is **not** claimed.
- **Encrypted DNS**: DoH settings are written to WebView2's `Local State` before engine launch; changing DNS requires restarting the browser engine.
- **Process Memory**: While the native Rust host uses minimal RAM, total browser memory includes Chromium/WebView2 renderer, GPU, and utility subprocesses.
- **UI-Driven Controls for New Settings**: `ask_download_dir`, `download_dir`, and `block_autoplay` are implemented in `Settings` and `engine.rs` (`--autoplay-policy=user-gesture-required`); full settings-panel UI rows for per-download prompt dialog and custom filter-list subscription editor are tracked as follow-up work.
- **Code Signing & Store Identity**: `store\identity.json` contains explicit placeholders until Partner Center values and Authenticode signing are configured.
