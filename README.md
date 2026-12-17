# PID Departures for Braiins Deck

An unofficial open-source departure board for Prague Integrated Transport (PID), built in Rust and WebAssembly using the official Braiins WASM SDK and Golemio API.

**Version 0.1.6 — initial repository setup.** The source code and downloadable .nar installation package are prepared; their upload to this repository is pending.

## Features

- Five upcoming departures with large, readable rows.
- Stop name, CIS ID or GTFS stop ID selection; optional line and destination filters.
- Real-time predictions, scheduled-time fallback, delays, and stale-data warnings.
- Offline demo in widget settings.
- Separate Rust data model and Braiins Deck renderer for future HUB75 LED-board integration.

## Installation and distribution

The installable archive is named `PID-Departures-0.1.6.nar`. When the distribution files are uploaded, download the NAR and verify its SHA-256 checksum. Install using the Deck local web administration: **Display Widgets → Install Widget**, then add PID Departures to a fullscreen scene (1280 × 480). Third-party NAR upload requires display application packages 26.10 or later.

For live data, create a Generic token account with your own [Golemio API key](https://api.golemio.cz/api-keys), bind it to Golemio API in widget settings, and enter a station selector. CIS ID 62901 (Vozovna Žižkov) is an example. Leave unwanted fields blank. Never put API keys in Git, URLs, screenshots or issues. Demo mode works offline.

The release was compiled for WASM with Rust 1.97.1 and SDK ABI 0.6.0 (upstream revision `283080a5961b43777a732291cec282441ea580f4`). All 16 Rust tests and a WASM smoke test passed; the exact release was not independently tested on physical Deck hardware.

SHA-256 of the prepared NAR: `926f4ecd76acdbab8f70ec728ca1a5817c707793aa4f554de2e8e0b1075b13e8`.

## License

GPL-3.0-or-later. Independent project, not an official Braiins, PID, ROPID or Golemio product.

SDK: [BraiinsForge/bmc-main](https://github.com/BraiinsForge/bmc-main). Data: [Golemio public transport API](https://api.golemio.cz/pid/docs/openapi/).
