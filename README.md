# PID Departures for Braiins Deck

An unofficial, open-source departure board for Prague Integrated Transport (PID), built in Rust and WebAssembly for the Braiins Deck using the official Braiins WASM SDK and the Golemio public transport API.

![PID Departures on Braiins Deck](assets/pid-departures-preview.png)

**Current version: 0.1.6** · [Český návod](docs/README.cs.md) · [Changelog](CHANGELOG.md)

## Download and installation

Download **[PID-Departures-0.1.6.nar](dist/PID-Departures-0.1.6.nar)** (use GitHub's Download raw file button). The NAR is the installable widget, not a ZIP or firmware image. See [distribution and verification](docs/DISTRIBUTION.md) for the checksum, source build, licensing and release procedure.

1. Update your Deck through its normal software update process. Third-party NAR upload requires display application packages 26.10 or later; the widget was built against SDK 0.6.0 from the stable-26.09 SDK revision.
2. Open the Deck's local web administration and navigate to **Display Widgets → Install Widget**.
3. Review the third-party software warning and upload the NAR.
4. Add PID Departures to a fullscreen scene (1280 × 480).
5. To test offline, enable **Demo režim** in widget settings. No API account is needed for demo.
6. For real data, create a **Generic token** account under connected accounts using your own [Golemio API key](https://api.golemio.cz/api-keys). Restrict the account's allowed host to `api.golemio.cz` if available. Bind the account to **Golemio API** in the widget. Disable demo mode.
7. Enter one station selector, save the scene, and open it. Verify the footer reports v0.1.6.

For an existing installation, upload the new NAR with the same widget UID. The existing account should not need to be recreated. Refresh the browser to pick up updated field definitions.

## Features

- Five upcoming departures sorted by predicted departure time, with larger row spacing and text.
- Stop selection by CIS ID, GTFS stop ID or exact name; optional line and destination filters.
- Live prediction, scheduled-time fallback, cancellation handling, and delay display.
- Refresh every 30 seconds; per-second countdown and stale-data warnings.
- Configurable offline demo (from web settings only).
- Host-managed credential substitution: the widget package contains no API key.
- Device-independent data model and filtering for future HUB75 LED-board integration.

## Configuration

All text fields are optional and initially empty. Enter at least one valid stop selector for live data, and leave unwanted filters empty. The UI and widget are currently in Czech. Multiple values are separated by a semicolon.

| Deck field | Meaning | Example |
|---|---|---|
| Nadpis | Optional title, otherwise derived from stops | |
| Zastávky | Exact stop names | Florenc |
| CIS ID | Station/node ID; highest priority | 62901 |
| GTFS ID | Platform-specific stop ID | U837Z1P |
| Linky | Exact line identifiers (case-insensitive) | 9; 11 |
| Směry | Case-insensitive substring of destination | Bílá Hora |
| Demo režim | Offline fictional data | Off |
| Golemio API | Bound Generic token account | Your account |

CIS takes precedence over GTFS, which takes precedence over name. Numeric values left in the legacy GTFS field are treated as CIS IDs. Use the [PID stop registry](https://data.pid.cz/stops/json/stops.json) to find identifiers. Empty values mean no filter; there is no need to type a placeholder.

**Never** put a Golemio token into Git, URL parameters, configuration text fields, screenshots or issues. The Deck substitutes the credential placeholder into an HTTPS header. The API key is managed by the host rather than the WASM guest.

## Compatibility and status

- Braiins Deck, fullscreen rectangular viewport: 1280 × 480.
- SDK/ABI 0.6.0, pinned upstream revision `283080a5961b43777a732291cec282441ea580f4`.
- NAR installation via the web interface requires display packages 26.10+; use the normal firmware/package update flow.
- Release 0.1.6 passed 16 Rust integration tests, the compiled-WASM SDK mock, manifest validation against 26.09 and 26.11 schemas, and NAR round-trip extraction. The hardware UI, actual runtime fuel budget and live API with a valid token were not independently tested for this exact build.

The query fetches up to 20 departures in the next 60 minutes and filters locally. A busy station with restrictive filters may have additional matching departures outside that sample. Unknown departure predictions are marked with `~`. Old data are flagged after 65 seconds and hidden after five minutes. Golemio availability, API terms and quotas apply.

## Build from source

On a Linux/macOS system with Git, Git LFS, Nix and flakes enabled, check out the official SDK into a separate directory:

```bash
git clone --branch bmcpkgs/stable-26.09 https://github.com/BraiinsForge/bmc-main.git
cd bmc-main
git checkout 283080a5961b43777a732291cec282441ea580f4
git lfs pull
nix develop
```

From inside the Nix development shell:

```bash
/path/to/pid-departures-braiins-deck/tools/build.sh /path/to/bmc-main
```

Use a clean SDK checkout: the script adds this crate to the widget workspace, installs the pinned workspace lockfile, runs tests, builds WASM and uses `nix-store` to produce the NAR if available. For a graphical preview, try `just wasm::dev pid-departures` in the upstream checkout (native GPU/Wayland dependencies required).

## Project layout

- `src/core.rs` — device-independent URL construction, data parsing and selection; portable foundation for HUB75.
- `src/deck.rs` — SDK lifecycle, credential-protected polling and canvas rendering.
- `manifest.json` — widget identity, optional fields and credential slot.
- `tests/departures.rs` — deterministic Rust integration tests.
- `tools/smoke.mjs` — test of the compiled WASM with a simulated SDK host.
- `tools/build.sh`, `workspace-Cargo.lock` — build and pinned dependencies.
- `dist/` — prebuilt NAR and SHA-256 checksum.

## License and acknowledgements

Source: [GPL-3.0-or-later](COPYING). The project is independent and is not an official Braiins, PID, ROPID or Golemio product. The Braiins SDK is from [BraiinsForge/bmc-main](https://github.com/BraiinsForge/bmc-main). Data are supplied by [Golemio](https://api.golemio.cz/pid/docs/openapi/) / PID and are subject to their own terms. See the [official widget packaging guide](https://github.com/BraiinsForge/bmc-main/blob/bmcpkgs/stable-26.11/docs/uploading-wasm-widgets.md).
