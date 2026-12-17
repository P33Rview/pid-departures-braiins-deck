# Distribution

## Release 0.1.6

- Installation archive: [PID-Departures-0.1.6.nar](../dist/PID-Departures-0.1.6.nar)
- [SHA-256 checksum](../dist/SHA256SUMS)
- Complete corresponding source: this repository at the release commit/tag `v0.1.6` (when published), the pinned SDK revision, the lockfile, scripts and license.
- License: GPL-3.0-or-later. Preserve the license and provide corresponding source when redistributing the binary.

The archive contains the WASM widget, manifest, icon and executable launcher. It includes no token or user configuration. Install via Deck's web UI; do not flash it as firmware.

Verify the downloaded archive on Linux:

```sh
cd dist
sha256sum -c SHA256SUMS
```

On macOS, use `shasum -a 256 -c SHA256SUMS`.

## Release process for maintainers

1. Bump the crate and manifest versions, update the display footer, README and changelog.
2. Use a fresh checkout of the pinned SDK and run `tools/build.sh` as described in the README.
3. Run Rust tests and the WASM smoke tests; validate the manifest, archive layout and executable permission of the launcher. Test on a real Deck if available.
4. Copy the exact NAR to `dist/` and regenerate `dist/SHA256SUMS` from the directory.
5. Commit source and distribution files together. Create a version tag and upload the NAR and checksum to a GitHub Release. Use the same versioned source tag for corresponding source.
6. Include compatibility and any unverified aspects in the release notes.

This release artifact was compiled with Rust 1.97.1 for `wasm32-unknown-unknown` in release mode. The supplied archive was packed and unpacked using `nix-archive` 0.6.0 (see `tools/nar-tool`); the build script also supports the standard `nix-store --dump` packaging route. Builds made on other machines may not be byte-identical.
