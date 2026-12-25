# Stride Browser Background Audio Memory Analysis

## Protection Behavior
- `ICoreWebView2_8::IsDocumentPlayingAudioChanged` sets `tab.audio = true` (`TabState::AudioActive`).
- Both `tick()` and `discard_inactive()` strictly skip any tab where `audio || pip` is true, so **YouTube and Spotify background audio continues uninterrupted** across tab switches.
- Once audio stops, the tab becomes eligible for normal `Background` → `Sleeping` → `Discarded` transitions.

## Measured Memory Cost
- **Full `youtube.com/watch` (`p6ZxI5_A69M`)**: `602.3–687.9 MB` Private (host: `8.4 MB`, renderer: `314.9–327.9 MB`, GPU: `211.1–246.9 MB`).
- **Official Lite YouTube Mode (`Ctrl+Shift+Y`, `youtube-nocookie.com/embed/`)**: **`260.2 MB` Private** (`-56.8%` vs full watch page; renderer: **`59.1 MB`**).
- **Separate native playback engine**: `mpv`/`vlc` are not installed on this machine, and extracting direct YouTube audio streams outside official embeds violates YouTube's playback/API restrictions.
