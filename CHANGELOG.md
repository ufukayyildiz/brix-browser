# Changelog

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
