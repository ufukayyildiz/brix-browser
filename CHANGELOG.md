# Changelog

## 0.2.6 — 2026-12-20

- Updated Tauri and the desktop CLI to 2.13.1, tauri-build to 2.8.1, Vite to 8.4.4 and setup-node to 7.2.0.
- Resolved overlapping npm lockfile updates and retained the previous browser compilation targets for macOS WebKit compatibility.
- Raised the development Node requirement to 22.12 or newer.
- Packaged the merged dependency updates for the signed macOS direct-download and in-app update channels.

## 0.2.5 — 2026-12-19

- Reduced the tab and address rows by 20 px in total, including matching native page bounds.
- Corrected the default Downloads location; added a backup for custom folder permissions and a renewal notice instead of silently changing a saved destination.
- Added first-launch Turkish/English language selection and terms, with a local versioned acceptance record.
- Added separate, optional error reporting with limited codes, no raw messages or browsing data, a bounded outbox, and 30-day server retention.
- Added an owner-only error view alongside the Console statistics. Console deployment is managed separately.

## 0.2.4 — 2026-12-19

- Made the bookmarks bar thinner, with a soft sage background and its separator below the band.
- Added bookmark name and HTTPS address editing from Settings or a right-click on a saved bookmark.
- Added first-party HTTPS favicons with lazy loading, bounded in-memory caching and a letter fallback.

## 0.2.3 — 2026-12-19

- Added a persistent show/hide preference for the bookmarks bar and a right-hand overflow list.
- Added explicit HTTPS checks for native download redirects and final response URLs.
- Required native confirmation before admitting each file download; inactive applications and hidden tabs cannot silently create a download destination.
- Added opt-in installation statistics with a fixed five-field payload, separate from browsing data and off by default.
- Kept release publishing and statistics backend code in a separate private project.
- Added native download policy tests and documented the real WebKit verification limits.
- Published a Developer ID signed, Apple notarized macOS Apple Silicon DMG and a signed in-app update archive.

The interactive website demo illustrates the interface; it does not browse external websites or benchmark memory use. Windows/Linux browsing and the Intel download remain unavailable for production use.
