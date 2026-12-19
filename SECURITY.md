# Security Policy

## Supported versions

Security fixes are provided for the latest stable Brix Browser release only.
The current stable release is **0.2.3**. Update older installations before
reporting an issue that may already be fixed. Preview builds and older
releases do not receive separate security backports.

The macOS direct-download build is the currently verified distribution.
Windows and Linux builds are experimental; browsing is disabled on these
platforms until equivalent network protections are implemented and verified.
An App Store build receives updates through Apple, independently of the
direct-download update channel.

## Report a vulnerability privately

Email **[ufuk@brix.tr](mailto:ufuk@brix.tr)** with the subject
`Brix Browser security report`. Reports in Turkish or English are welcome.
Do not disclose an unpatched vulnerability in a public issue or pull request.

Include, when available:

- The Brix Browser version, operating system version and installation channel.
- The affected component and the security impact you observed.
- Minimal reproduction steps using accounts and data you control.
- Relevant source locations or sanitized logs and screenshots.

Do not send passwords, cookies, access tokens, private keys, personal browsing
history or other people's data. Use test data and redact sensitive material.
If a report requires sensitive evidence, describe it first so a suitable
transfer method can be agreed upon.

The maintainer aims to acknowledge reports within seven business days and
provide a status update within 30 days. These are targets, not guaranteed
resolution deadlines. Disclosure timing will be coordinated with the reporter
after the impact and available fixes are understood. Reporter credit is given
with consent; requests for confidentiality are respected. There is currently
no paid bug bounty program.

## Scope and testing boundaries

Reports concerning Brix Browser's own code, dependencies, packaging and update
delivery are welcome. Test only installations, accounts and data you own or
are explicitly authorized to assess. Stop testing if other people's data
becomes accessible. Do not perform denial-of-service testing or unsolicited
testing against the live update service or third-party websites.

For issues in macOS WebKit, Windows WebView2, Linux WebKitGTK or another
upstream component, include the relevant upstream advisory or version when
known. Brix Browser may also need a mitigation, dependency update or
distribution change; an upstream dependency does not by itself make a report
out of scope.

## Security boundaries

- Remote web content must not receive the local interface's Tauri IPC or
  filesystem permissions. Browsing accepts HTTPS destinations; certificate
  validation must not be bypassed.
- The direct-download macOS app uses App Sandbox. Settings, history,
  favorites and site data remain in the app's container. Downloads may be
  written to Downloads or a folder explicitly selected by the user.
- Brix Browser does not implement a password manager. A website processes
  passwords entered into its own forms; HTTPS does not establish that the
  website is trustworthy.
- Optional installation statistics are off by default. The fixed native payload
  contains only a random installation UUID, version, platform, architecture and
  distribution channel. It cannot serialize the browser state, history, tabs,
  passwords, cookies or page contents. Opt-out discards the local identifier;
  server records expire after 90 days. Aggregate download counters expire after
  365 days. Neither metric is proof of a unique human or completed installation.
- Statistics reports are private service-binding RPC, behind the existing Brix
  Console authentication and owner checks. There is no public statistics panel
  or report endpoint on the download Worker.
- Direct macOS updates are delivered over HTTPS, verified with Sparkle's
  pinned Ed25519 public key and distributed as Developer ID signed,
  notarized applications. A published version's artifacts are immutable.
- Apple signing credentials, the Sparkle private signing key and Cloudflare
  publishing credentials must remain outside the repository. CI credentials
  belong in protected secret storage and must not be printed in build logs.

These controls and the presence of a security policy are not a guarantee that
the application is free of vulnerabilities. See the README for current
platform limitations and installation details.
