# Security

- **TLS & Certificates**: Certificate validation is strictly enforced by WebView2. Stride Browser never disables TLS verification or ignores certificate errors.
- **Encrypted DNS (DoH)**: Supports Google, Cloudflare, Quad9, AdGuard, OpenDNS, CleanBrowsing, or custom HTTPS DoH endpoints via WebView2 `Local State`.
- **Sensitive Data Storage**: OAuth refresh tokens are encrypted at rest with Windows DPAPI (`CryptProtectData` / `CryptUnprotectData` in `src/store.rs`).
- **Download Safety**: Completed downloads missing a Zone.Identifier stream are tagged with `ZoneId=3` (`mark_web` in `src/dl.rs`) so Windows SmartScreen/Attachment Manager checks them on launch.
- **Pop-up & External Window Guard**: Non-user-initiated `NewWindowRequested` events are blocked.
- **Malware & Cryptominer Blocking**: Stride Shield blocks known cryptomining/malicious telemetry domains at the network layer (`src/adblock.rs`).
- **Atomic Config Writes**: Settings, bookmarks, history, and shield config write to `.tmp` before renaming to avoid corruption.
- **No Unnecessary Background Services**: Zero background daemons or telemetry services.

## Reporting a Vulnerability

Please do **not** open a public issue for security vulnerabilities. Report them privately through [GitHub Security Advisories](https://github.com/Tcode-Motion/Stride-Browser/security/advisories/new).
