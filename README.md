# GC Launcher — Slint

A Rust launcher prototype for Assetto Corsa. The UI is Slint-only; egui is not used.

## Target test environment

- Canvas: 1600 × 739 (fixed)
- Device: POCO F7
- HyperOS: 4.0.3.0.XOLMIXM
- GameHub: 6.3.2
- FEX: Fex_20261109
- Wine: wine10.6-arm64x-2
- DXVK: dxvk-2.3.1-arm64ec-async
- Turnip: turnip-v26.3.0-b12
- Translation preset: Extremo

These are test notes, not hard runtime dependencies.

## Current UI structure

- `ui/theme.slint`: shared palette, typography and geometry constants.
- `ui/components.slint`: buttons, tabs, fields, checkbox, tick slider, tooltip and popup primitives.
- `ui/screens/drive-practice.slint`: Practice mockup.
- `ui/screens/drive-race.slint`: Race mockup with opponent rows.
- `ui/screens/drive-hotlap.slint`: Hotlap mockup with opponent rows.
- `ui/drive-header.slint`: shared car/track preview cards and time/weather/track controls.
- `ui/drive-stats.slint`: best-lap, distance, preset and assist sidebar.
- `ui/main.slint`: fixed-size 1600 × 739 application shell, horizontal navigation, renderer status and screen composition.
- ``src/main.rs`: renderer and screen selection, plus native startup error dialogs; Windows GUI subsystem (no console window).
- `build.rs`: Slint compilation.

The dark palette is aligned to Content Manager's default resource colors. The layout is based on its Quick Drive XAML structure and available reference captures, but it is not a verified pixel match. Car and track preview images are still text placeholders; no external image sidecars are required. Roboto Regular is imported by the Slint UI and embedded into the executable through `EmbedFiles`; the build script materializes the source font only inside the build workspace.

## Renderer comparison

The executable includes Slint's software renderer and FemtoVG GPU renderer. The active renderer is shown in the header. Selection is made at process startup (restart required):

```powershell
\\.\\gc-launcher.exe --renderer=software
\\.\\gc-launcher.exe --renderer=femtovg
```

FemtoVG uses OpenGL. If the GameHub translation layer does not expose a compatible OpenGL implementation, that mode may fail to start; software remains the baseline.

Select a visual mode at startup:

```powershell
\\.\\gc-launcher.exe --mode=practice
\\.\\gc-launcher.exe --mode=race
\\.\\gc-launcher.exe --mode=hotlap
```

## Build locally

Install Rust stable and the Windows MSVC C++ build tools, then run:

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --target x86_64-pc-windows-msvc
```

Output:

`target\x86_64-pc-windows-msvc\release\gc-launcher.exe`

## GitHub Actions

The workflow runs a Linux compile check and builds the Windows x64 executable with `crt-static`. On a successful run, download the `gc-launcher-windows-x64` artifact from the Actions run page. The artifact contains the executable only.

## Portability and privacy status

- No .NET, egui, Steam integration, installer, or companion service.
- No telemetry, analytics, crash uploads, cloud sync, or runtime network calls are implemented.
- The MSVC C runtime is requested statically for the Windows build.
- Roboto Regular is referenced by the Slint source and embedded into the executable using `EmbedFiles`; the build workspace materializes the source font temporarily.
- The Windows C runtime is statically linked with `crt-static`; other Windows system libraries remain OS dependencies.
- The Windows artifact contains only `gc-launcher.exe`; the font is not a runtime sidecar.
- Hotlap includes a visual opponent/ghost list as requested. This is an intentional deviation from Content Manager's original solo Hotlap layout, which focuses on ghost laps rather than an AI race grid.
- GitHub Actions and the public repository retain normal platform metadata and build logs.

Roboto Regular is distributed under Apache License 2.0. Its license and copyright notice are in `assets/fonts/`.

See [PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md). Requirements are not proof of completed audits.
