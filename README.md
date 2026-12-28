# Creature Journal for Sailfish OS

Native Sailfish OS port of [Creature Journal](https://codeberg.org/Mysteryhack/creature-journal), targeting the Jolla Phone (2026) with Sailfish OS 5 on aarch64.

## Status

Rust core for card parsing, creature models, collections, journal storage, event caching and ALTCHA solving, plus QML journal/collection/player pages, an API client, player registration, NFC scanning through `ndef-read`, and discovery synchronization. A Sailfish SDK build and on-device testing are still required.

## Build

The build requires the Sailfish SDK and the Rust `aarch64-unknown-linux-gnu` target.

```sh
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu --manifest-path backend/Cargo.toml
sfdk build
```

## Harpoon releases

Pushing a version tag such as `0.1.0` builds an aarch64 RPM for Sailfish OS 5.1 and publishes it as a GitHub release asset for Harpoon. The package version in `rpm/creature-journal-sailfish.spec` must match the tag.

## Rust core tests

```sh
cd backend
cargo test
```

## Upstream and license

Upstream source: https://codeberg.org/Mysteryhack/creature-journal

Creature Journal is licensed under GPL-3.0; see `LICENSE`.
