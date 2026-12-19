# Dependency maintenance patches

These are local source patches, not advisory ignores. Original third-party
copyright and license files are retained. Sparkle is fetched separately and
remains excluded from Git.

## serde_with 3.25.0

Source: the published crates.io `serde_with` 3.25.0 archive (the locked registry
checksum before patching is recorded in Git history). The optional Chrono
adapter and its feature aliases are unavailable in this patch. Chrono was not
selected by any Brix Browser target or feature; Cargo nevertheless retained
its optional dependency in the lockfile. The adapter's cfg conditions are
replaced with `any()` (always false), and its manifest dependency, aliases,
feature forwarding and dedicated integration test target are removed.
All serialization paths Brix Browser actually uses remain upstream code.

This closes RUSTSEC-2026-0543 by removing the dependency, not suppressing the
warning. Do not enable Chrono adapters through this patch. Remove the patch
when Tauri no longer needs serde_with, or upstream provides a maintained
dependency graph without the Chrono adapter.

## tauri-plugin-single-instance 2.5.5

Source: https://crates.io/crates/tauri-plugin-single-instance/2.5.5
The Linux `zbus` requirement changes from 5.9 to 6.7. The standalone
`zbus_names`, `zvariant` and `zvariant_derive` crates have moved into zbus 6.
The Linux implementation uses the async connection API driven through
`zbus::block_on`, replacing the removed `blocking` module. Its live connection
continues on zbus 6.7's default helper runtime after setup returns. Names and
object paths are validated before connection setup; name ownership and the
application callback API are preserved.
macOS uses Brix Browser's existing native application registry instead.

Upstream tracking: https://github.com/tauri-apps/plugins-workspace/issues/3716
Remove the patch when a compatible stable upstream plugin release includes
the zbus 6 transition. Validate Linux builds before removing or modifying it.

## Verification

Run `cargo audit` without ignored advisories, normal locked application tests,
and the cross-platform checks workflow. Linux additionally runs the upstream
single-instance lifecycle and error-handling tests inside disposable D-Bus
sessions, using the app lockfile as the version baseline. A future dependency update that
requests an omitted Chrono feature must fail resolution and be reviewed.
