# Creature Journal for Sailfish OS

Native Sailfish OS port of [Creature Journal](https://codeberg.org/Mysteryhack/creature-journal), targeting the Jolla Phone (2026) with Sailfish OS 5 on aarch64.

## Status

Rust core for card parsing, creature models, collections and journal storage, plus QML journal/collection pages, an API client, NFC scanning through `ndef-read`, and discovery synchronization. A Sailfish SDK build and on-device testing are still required.

## Build

The build requires the Sailfish SDK and the Rust `aarch64-unknown-linux-gnu` target.

```sh
rustup target add aarch64-unknown-linux-gnu
sfdk build
```

## Rust core tests

```sh
cd backend
cargo test
```

## Upstream and license

Upstream source: https://codeberg.org/Mysteryhack/creature-journal

Creature Journal is licensed under GPL-3.0; see `LICENSE`.
