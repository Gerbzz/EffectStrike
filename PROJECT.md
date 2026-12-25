# EffectStrike

EffectStrike is the PWDS Strike Suite motion graphics, visual effects compositing, and rotoscoping application (`Gerbzz/EffectStrike`), built in Rust with a native `egui` / `wgpu` desktop frontend and headless CLI.

## Architecture

- **Desktop App (`apps/effectcraft`)**: Builds the `effectstrike` (`effectstrike.exe`) GUI binary with embedded `EffectStrike.ico` and Windows `VERSIONINFO`.
- **Headless CLI (`apps/effectcraft-cli`)**: Builds `effectcraft-cli` (`effectcraft-cli.exe`) for frame/sequence rendering, project inspection, automation, and MCP server access.
- **Core Workspace (`crates/*`)**:
  - `project`, `keyframe`, `path`, `geom`, `color`, `text`, `raster`: document model, timeline properties, vector/text primitives, and raster buffers.
  - `effects`, `expr`, `script`, `plugin`, `helper-host`: built-in effects, expression evaluation (`boa_engine`), scripting, sandboxed WebAssembly plug-ins (`wasmi`), and crash-isolated out-of-process effect helpers.
  - `render`, `gpu`, `media`, `export`, `interchange`, `aep`, `psd`, `pdf`, `svg`, `lottie`, `model`: CPU/GPU compositors (`wgpu`), media codecs (`craft-libs` / `filmcraft`), After Effects `.aep` import, and render queue export.
  - `track`, `segment`, `sam2`: motion tracking and SAM 2 object segmentation / rotoscoping.
  - `engine`, `host`, `automation`, `ui-egui`: command engine, platform host integration, MCP automation server, and `egui` desktop interface.

## Upstream Baseline

- **Upstream Repository**: `https://github.com/storytold/effectcraft`
- **Pinned Version / Commit**: `v0.27.1` (`7bbc768641a88f9f96b580aa67be86565507f612`)
- **Upgrade Branch**: `upgrade/craft-20261225`
- **Previous Archived Snapshot**: `archive/pre-20261225` (`0311bdc34d0dc10c2d18ff7875b4f52d483e5e27`)

Original MIT and Apache-2.0 licenses, `NOTICE`, and `ATTRIBUTION.md` are preserved. See [`SOURCE_SCOPE.md`](SOURCE_SCOPE.md) for the exact fork boundary and licence scope.

## Strike Branding & Isolation Customizations

- **Executable & App Identity**: Cargo package `effectcraft` outputs `effectstrike.exe` (`ProductName = "EffectStrike"`, `APP_ID = "org.strike.effectstrike"`, launcher bundle `com.pwds.effectstrike`).
- **Icons & Marks**: Uses first-party `assets/branding/EffectStrike-logo.{svg,png}`, `assets/branding/icons/EffectStrike.ico`, and `assets/branding/PWDS-logo.png` (separate brand terms in `assets/branding/LICENSE-brand.txt`). Upstream ArtCraft icons, wordmarks, agent rules, and CI workflows have been removed.
- **Per-User Data Isolation**:
  - Windows config/data: `%APPDATA%\EffectStrike`
  - Windows disk cache: `%LOCALAPPDATA%\EffectStrike\Disk Cache`
  - Portable mode (`portable.txt` beside `effectstrike.exe`): `EffectStrikeData`
  - Override env var: `EFFECTSTRIKE_CONFIG_DIR` (fallback `EFFECTCRAFT_CONFIG_DIR`)
  - macOS: `~/Library/Application Support/EffectStrike` / `~/Library/Caches/EffectStrike/Disk Cache`
  - Linux: `$XDG_CONFIG_HOME/effectstrike` (`~/.config/effectstrike`) / `$XDG_CACHE_HOME/effectstrike/disk-cache`
- **Upstream Auto-Updates Disabled**: `EffectcraftApp::disable_updates()` is enforced at startup, `startup_update_check()` returns `false`, and the upstream `--finish-update` hook is removed so upstream ArtCraft releases never overwrite EffectStrike.
- **Software DX12 Guard**: Skips Microsoft Basic Render Driver on hosted Windows runners, falling back cleanly to CPU compositing.

## Build & Local Verification

Requires Rust `1.95.0` or newer:

```powershell
# Inspect workspace metadata
cargo metadata --no-deps

# Build desktop app and CLI (locked)
cargo build --release --locked -p effectcraft -p effectcraft-cli

# Run desktop app with demo composition
cargo run --locked -p effectcraft --bin effectstrike -- --demo

# Smoke-check CLI
cargo run --locked -p effectcraft-cli -- info --empty
```

## Windows Release Workflow

Release packaging is defined in [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) (`windows-latest`, triggered via `workflow_dispatch` or `v*` tags):

1. Builds `effectstrike.exe` (GUI, static CRT) and `effectcraft-cli.exe` (console, static CRT) for `x86_64-pc-windows-msvc` with `EFFECTSTRIKE_REQUIRE_WINRES=1`.
2. Validates PE headers (machine `0x8664`, GUI subsystem `2` / console subsystem `3`), `ProductName = "EffectStrike"`, and `effectcraft-cli.exe --version`.
3. Packages `EffectStrike-windows-x64.zip` (with `portable.txt`, `strike-app.json`, licenses, and docs) alongside `build-manifest.json` containing SHA-256 checksums, version, commit, and binary names.
4. Uploads the workflow artifact and publishes a GitHub Release on `v*` tags.

Launcher integration metadata is declared in [`strike-app.json`](strike-app.json).
