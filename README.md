<div align="center">
  <img src="src-tauri/icon.svg" width="88" height="88" alt="Brix Browser logo">
  <h1>Brix Browser</h1>
  <p><strong>A lightweight macOS browser. Give your tabs a rest.</strong></p>
  <p>Native WebKit · Sleeping tabs · Local bookmarks · Signed automatic updates</p>
  <p>
    <a href="https://brixyazilim.com/tools/brix-browser/en#browser-downloads"><strong>Download for Mac</strong></a> ·
    <a href="https://brixyazilim.com/tools/brix-browser/demo"><strong>Try the interactive demo</strong></a> ·
    <a href="https://github.com/ufukayyildiz/brix-browser/issues">Report a bug</a>
  </p>
  <p>
    <a href="https://github.com/ufukayyildiz/brix-browser/actions/workflows/checks.yml"><img src="https://github.com/ufukayyildiz/brix-browser/actions/workflows/checks.yml/badge.svg?branch=main" alt="Source checks"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-43664b" alt="MIT license"></a>
    <img src="https://img.shields.io/badge/macOS-12%2B-43664b" alt="macOS 12 or later">
    <img src="https://img.shields.io/badge/interface-English%20%2B%20Turkish-43664b" alt="English and Turkish interface">
  </p>
</div>

![Brix Browser interface illustration: tabs, address bar, bookmarks and sleeping tabs](docs/assets/browser-preview.svg)

Brix Browser is an open-source **WebKit browser for Mac**, built with **Tauri 2 and Rust**. It uses the web engine already provided by macOS rather than bundling Chromium or a Node.js runtime. Keep a small number of tabs loaded, put the rest to sleep, and return to them when you need them.

The goal is a simple browser with fewer loaded pages and clear control over local data. Lower memory use is a design goal; RAM, battery life and speed have not been benchmarked against other browsers.

## What you can do

| Feature | How it works |
| --- | --- |
| **Tabs and navigation** | Open tabs, search or enter an address, go back/forward and use familiar keyboard shortcuts. |
| **Sleeping tabs** | Keep 1, 2, 3, 5 or 8 ordinary tabs loaded. Inactive tabs also sleep after a configurable timeout. |
| **Keep a tab awake** | Protect a music player, meeting or unfinished task from automatic sleeping. |
| **Bookmarks** | Save with the star or `⌘D`; edit names and HTTPS addresses, search saved pages, and show or hide the compact, softly tinted bar. Site favicons appear alongside names; overflow opens in a list on the right. Right-click a bookmark to edit it. |
| **Local history** | Search and reopen up to 500 visits from the last 30 days. Clear history or turn recording off. |
| **HTTPS-only browsing** | Plain HTTP and unsupported external schemes are refused. Certificate errors are not bypassed. |
| **Download consent** | Each file needs a native confirmation before a destination is created. Download redirects must remain HTTPS. |
| **Automatic updates** | Direct Mac builds check every 12 hours, download verified updates inside the app and install when the app closes. |
| **English and Turkish** | Follow the system language or choose either language in Settings. |
| **A fresh start** | Begin with an empty tab by default; restoring previous tabs is optional. |

**Sleeping a tab unloads its page.** Unsaved forms, scroll position and back/forward history may be lost. Keep important tabs awake; those tabs are excluded from the loaded-tab limit.

## Try it or install it

The [interactive interface demo](https://brixyazilim.com/tools/brix-browser/demo) lets you explore tabs, sleeping controls and bookmarks. It is a simulation: it does not browse external websites, run WebKit, or measure memory use.

For real browsing:

1. [Download the latest signed DMG](https://brixyazilim.com/tools/brix-browser/en#browser-downloads).
2. Open the DMG and drag **Brix Browser** into **Applications**.
3. Launch the installed application. Existing Developer ID signed installations receive future direct-channel updates in the app.

The download page reads the release service at request time, so it follows the published version rather than a version hardcoded into this README. The direct Mac package is Developer ID signed and notarized; update archives are also checked against the app's pinned Sparkle public key.

| Platform | Availability |
| --- | --- |
| **macOS 12+ · Apple Silicon** | Signed DMG and in-app updates. |
| macOS Intel | Packaging support exists; download stays unavailable until a verified package is published. |
| Windows / Linux | Experimental source/build workflows. Browsing is disabled until equivalent network protections are implemented. No production download is offered. |
| Mac App Store | A separate distribution channel; availability depends on Apple's publication status. Store builds update through Apple. |

## Your data and permissions

- No Brix account is required. History, bookmarks, preferences and WebKit site data stay on your Mac. They are not synced to Brix servers.
- First launch asks for Turkish or English and presents the [Turkish](docs/legal/TERMS.tr.md) or [English](docs/legal/TERMS.en.md) terms. The selected language and versioned acceptance stay on this Mac. You can read the terms again in Settings → Security.
- Optional error reporting is separate from usage statistics and off by default. It sends only limited error codes and technical version details, occurrence counts, minute-rounded times and random per-report IDs. It never sends raw error messages, browsing URLs, passwords or file paths. Reports expire after 30 days; the local outbox is capped at 100 reports and seven days. Settings → Security can stop reporting and clear pending reports. Network failures and crashes mean this is not a complete record of every error.
- Visible bookmark icons are requested directly from the saved site's HTTPS `/favicon.ico`, without browser cookies, authorization headers or a page referrer. No third-party favicon service is used. Requests do not follow redirects; small PNG/ICO images are cached in memory, with a letter fallback when unavailable.
- The Mac application uses **App Sandbox**. Downloads are staged inside its container, then exported to Downloads or a folder you explicitly select.
- The application does not read website password/form fields. Websites still receive the information you enter into their own forms; HTTPS does not prove that a website is trustworthy.
- URL queries and fragments are omitted from saved history/bookmarks. Titles and URL paths may still contain sensitive information. Local JSON files are access-restricted, not encrypted by the application.
- Optional installation statistics are **off by default**. If enabled, a fixed native payload sends only a random installation identifier, app version, platform, architecture and distribution channel. It excludes browsing history, URLs, passwords, page contents, cookies and file names. Turning it off discards the local identifier.
- Update/download requests reach the release service even when optional statistics are off. Hosting providers can process connection metadata; download counters are not a count of unique people or completed installations.

Read the [English privacy policy](https://brixyazilim.com/tools/brix-browser/privacy/en) and [security policy](SECURITY.md). This release does not offer private browsing, a password manager or browser extensions. WebKit compatibility and popup-dependent sign-in flows can differ from other browsers.

## Keyboard shortcuts

| Action | macOS |
| --- | --- |
| New / close tab | `⌘T` / `⌘W` |
| Focus the address bar | `⌘L` |
| Reload | `⌘R` |
| Toggle bookmark | `⌘D` |
| Switch tabs | `Control+Tab` |
| Back / forward | `Option+←` / `Option+→` |

## Build from source

Use Node.js 22.12 or newer (22 LTS recommended), Rust stable and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your operating system. On Mac, install Xcode Command Line Tools. The Vite build pins the previous browser compatibility targets so upgrading the build tool does not silently raise the macOS WebKit requirement.

```sh
git clone https://github.com/ufukayyildiz/brix-browser.git
cd brix-browser
npm ci
npm run macos:updater:prepare
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

For a local interface preview, run `npm run dev`. For a separate Mac test application:

```sh
npm run app:build -- --debug --bundles app --config tests/fixtures/tauri.config.json -- --locked
open 'src-tauri/target/debug/bundle/macos/Brix Browser Test.app'
```

The test app uses its own sandbox container. A real distribution identity is required to enable the direct updater; local ad-hoc builds do not receive that authority. On Mac, Rust tests may need `DYLD_FRAMEWORK_PATH="$PWD/vendor/sparkle"`.

### Project map

- `src/` — local interface, address editing, bookmarks, history and translations.
- `src-tauri/src/` — native tab lifecycle, HTTPS policy, storage and consent.
- `src-tauri/native/` — Mac download and update integration.
- `scripts/` — build, packaging, signing and verification.
- `tests/` — functional checks; Mac download policy tests also run in CI.
- `vendor/` — documented maintenance patches with upstream licenses retained.

The update/statistics server and its publishing credentials are maintained separately. This public repository contains the desktop client and packaging checks, not the private Worker, R2/D1 implementation or publishing keys.

## Help, contribute and share

Found a problem? [Open an issue](https://github.com/ufukayyildiz/brix-browser/issues) with your app version, macOS version, architecture and steps to reproduce. Use test data and remove private URLs and credentials. **Report security issues privately** using [SECURITY.md](SECURITY.md).

Contributions are welcome: keep changes focused, add functional coverage where useful, run the checks, and describe platform limitations. Third-party maintenance patches are documented in [vendor/README.md](vendor/README.md). Detailed Turkish implementation notes are in [docs/technical-notes.tr.md](docs/technical-notes.tr.md).

If Brix Browser is useful to you, star the repository or share the [demo](https://brixyazilim.com/tools/brix-browser/demo). A useful description is: *an open-source, lightweight macOS WebKit browser with sleeping tabs, local bookmarks and signed automatic updates*.

## License

Brix Browser's own source is [MIT licensed](LICENSE). Third-party components retain their licenses, including [Sparkle](licenses/Sparkle.txt). Built by [Brix Mühendislik](https://brixyazilim.com/tools/brix-browser/en).
