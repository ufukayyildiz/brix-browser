# Native download policy verification

Checked on macOS on 19 December 2026, for the 0.2.2 source tree. This is a
follow-up to the two unresolved engine questions in the earlier static review.

The application now implements its own WKDownload redirect decision. Every
redirect must have an HTTPS URL, a host and no embedded credentials before the
original delegate is called. Any refusal by that original delegate is retained.
The final response URL is checked again before destination admission. Local
HTTPS blob downloads continue through the existing Rust origin checks.

Every download now requires a separate native confirmation. The original Wry
destination callback, Rust transfer registration, staging directory creation
and destination selection happen only after approval. Cancel is the default
button. Hidden views, inactive applications, overlapping prompts and excess
prompt requests are refused. Closing a view dismisses its pending confirmation.
There is no remembered site permission or automatic approval path.

## Evidence

- `sh scripts/test-macos-downloads.sh` compiles the production Objective-C
  delegate into an offline functional test. It verifies URL policy decisions,
  preservation of an upstream refusal, no destination before consent, one
  admission per approval and cancellation/terminal handling. These checks run
  in the macOS source-checks workflow and compile with warnings as errors.
- A separate signed, sandboxed `com.brix.browser.downloadcheck` application
  exercised real WKWebView/WKDownload requests against an owned, temporary
  HTTPS fixture. The fixture served one 37-byte text file and a normal HTTPS
  redirect to that file, with no production bindings or stored user data.
- All four native runtime cases passed: a request denied by the consent
  boundary produced no destination; an approved tiny download produced the
  expected bytes; an approved HTTPS redirect reached the guarded redirect
  callback once; the production guard refused an inactive application request
  with no destination or file creation.
- The approval decisions in the first three runtime cases are controlled test
  decisions, not automated acceptance of a real user prompt. The production
  background refusal was exercised without that test override.
- 21 JavaScript tests, 23 Rust tests and the frontend build passed after the
  production changes. No network/TLS exceptions were introduced.

## Limits

The native UI automation service was unavailable, so a foreground click on the
real confirmation sheet was not exercised. This is separate from the tested
consent callback boundary and real background refusal; do not describe it as a
successful foreground UI test. The redirect checks included offline refusal
decisions and a normal real HTTPS redirect, without live bypass or exploitation
tests. No resource-exhaustion workloads were generated.

The application-level redirect and consent controls resolve the earlier
dependency on undocumented engine admission behavior. They do not establish
that the old build contained a vulnerability. The installed 0.2.1 application
was not modified by these tests; these changes need a new signed release before
they are present in existing installations.
