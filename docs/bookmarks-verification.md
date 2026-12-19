# Bookmark editing and compact bar verification

Version: 0.2.4. Checked on macOS Apple Silicon on 2026-12-19.

## Behavior

- The bar is 26 px high; the native content boundary is 134 px when shown and 108 px when hidden. The sage band has no top border; the browser chrome draws the separator below it.
- Right-click a bookmark, or use its pencil button in Settings → Favorites, to edit its name and HTTPS address. Cancel leaves it unchanged. Saving preserves order and creation time. A duplicate destination is rejected.
- Query strings, fragments and URL credentials are not persisted. HTTP and other schemes are rejected during editing as well as navigation.
- Icons load only when visible. The native command accepts only the trusted local shell and an existing saved bookmark. It requests the origin's `/favicon.ico` over validated HTTPS, without browser cookies, authorization or referrer, and does not follow redirects.
- PNG and ICO data are limited to 64 KiB; PNG dimensions and ICO directory bounds are checked. Unsupported or missing icons show a letter. Both caches hold at most 64 origins, only in memory, with at most four concurrent requests. No third-party favicon proxy is used.

## Checks

- JavaScript suite: 22 passing, including lazy icon loading, origin deduplication, concurrency, disconnected-node cleanup and rejection of remote image URLs.
- Rust direct-build suite: 26 passing; the network functional test is excluded by default. Store configuration: 24 passing.
- Explicit native HTTP-client functional check against `https://brixbms.com/favicon.ico`: passed using the same fetch and raster validation path as the app. The favicon is a 2,592-byte ICO. The sandboxed attempt could not resolve the host; the host-context run passed.
- Browser fixture uses the production bar, editor, icon loader and CSS with sample bookmarks. Save, Cancel, right-click edit, invalid HTTP address rejection, URL query/fragment removal, show/hide, 500-entry overflow and keyboard Escape passed. Narrow and 1,179 CSS-pixel windows had no clipped visible bookmark buttons or page horizontal overflow; no JavaScript errors were observed.
- Production UI build passed. App Store validation uses `BRIX_DISTRIBUTION=appstore` with `--no-default-features`; the latter flag alone is not the supported Store configuration.

The browser fixture uses sample data and a mock save callback; it does not establish installed-app IPC behavior. Rust tests separately verify edited-record serialization and native content bounds. No claim is made that a running installed copy has already applied this update.
