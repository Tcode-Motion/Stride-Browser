# Privacy

- **Local-First Storage**: Bookmarks, history, downloads, settings, and Stride Shield config are stored locally in `%LOCALAPPDATA%\Stride Browser` (or `data\` in portable mode, or package `LocalState` in MSIX).
- **No Built-in Telemetry**: Stride Browser sends no usage analytics or telemetry to the browser author.
- **Optional External Requests**:
  - Update checks (`Settings.updates`) only contact GitHub Releases if enabled.
  - Google Drive sync (`Settings.drive_sync`) is off by default and requires an OAuth `google.json` client config.
  - Page translation only sends text when explicitly triggered by the user.
- **Private & Burn Tabs**: Do not persist history, bookmarks, or download entries. Burn tabs auto-close and clear after a configured timer (5–60 minutes).
- **Tracker & Ad Blocking**: Stride Shield blocks common third-party ads and trackers by default (`src/adblock.rs`), with per-site pause and allowlist support.
