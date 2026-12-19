# GC Launcher — Slint

A clean-room, Slint-only Rust implementation of a portable Assetto Corsa launcher, initially targeting the GameHub environment on Android.

## Current target

- Display: 1600 × 739
- Device: POCO F7
- HyperOS: 4.0.3.0.XOLMIXM
- GameHub: 6.3.2
- FEX: Fex_20261109
- Wine: wine10.6-arm64x-2
- DXVK: dxvk-2.3.1-arm64ec-async
- Turnip: turnip-v26.3.0-b12
- Translation preset: Extremo

These are test-environment notes, not runtime requirements.

## Project rules

- Slint is the only UI framework. No egui.
- Rust application; no .NET, Steam dependency, installer, or companion service.
- Portable executable intended to live beside the Assetto Corsa installation.
- First milestone: faithful recreation of Content Manager's Drive → Quick Drive interface at the target resolution.
- Functionality follows after the visual structure is validated.

## Privacy baseline

The application must not include telemetry, analytics, advertising identifiers, automatic crash uploads, cloud sync, or unnecessary runtime network access. Logs must be local, minimal, opt-in where practical, and scrubbed of personal paths and identifiers.

See PRIVACY.md and SECURITY.md. These are project requirements; each implementation must be reviewed and tested before claiming compliance.

## Build

Run: cargo build --release

The GitHub Actions workflow performs formatting and compilation checks. It does not upload user data or require repository secrets.
