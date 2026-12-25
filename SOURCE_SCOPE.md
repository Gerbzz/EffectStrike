# EffectStrike Source Scope and Upgrade Boundary

## Upstream Pin

- **Upstream Repository:** `https://github.com/storytold/effectcraft`
- **Previous Fork Pin:** `0311bdc34d0dc10c2d18ff7875b4f52d483e5e27` (`v0.10.0`, 2026-10-15; archived at tag `archive/pre-20261225`)
- **Current Upstream Pin:** `7bbc768641a88f9f96b580aa67be86565507f612` (`v0.27.1`, 2026-12-25)
- **Commits Pulled:** `+6,320` commits ahead of `0311bdc34d0dc10c2d18ff7875b4f52d483e5e27`
- **Upgrade Branch:** `upgrade/craft-20261225`

## Upstream Hygiene Stripped (Commit 1)

To prevent upstream CI workflows, agent rules, and ArtCraft trademarks from leaking into `Gerbzz/EffectStrike`:

- Added `.gitattributes` (`* -text`) for byte-exact cross-platform checkout.
- Removed all upstream `.github/workflows/*`, `AGENTS.md`, `CLAUDE.md`, and `.mcp.json`.
- Removed upstream `docs/brand/*` and `assets/app-icon/*` (ArtCraft wordmarks and unicorn icons), plus upstream EffectCraft-branded screenshots (`docs/images/effectcraft-*.png`).

## First-Party EffectStrike Replay Scope

- **Brand Assets & Icons:**
  - `assets/branding/EffectStrike-logo.{svg,png}` and `assets/branding/PWDS-logo.png` (`LicenseRef-PWDS-Brand` in `assets/branding/LICENSE-brand.txt`).
  - `assets/branding/icons/EffectStrike.ico`, `EffectStrike.iconset/`, and `hicolor/` exports (carried forward from draft PR #10, SHA-256 verified in `assets/branding/icons/provenance.json`).
  - `apps/effectcraft/build.rs` embeds `assets/branding/icons/EffectStrike.ico`, sets `ProductName = "EffectStrike"`, `OriginalFilename = "effectstrike.exe"`, `InternalName = "effectstrike"`, and honors `EFFECTSTRIKE_REQUIRE_WINRES=1`.
  - `apps/effectcraft/Cargo.toml` sets `default-run = "effectstrike"` and `[[bin]] name = "effectstrike"`.
  - `apps/effectcraft/src/main.rs` embeds `EffectStrike-logo.png` for native window icons and the pre-rendered 256 px PNG for AppImage integration.
  - `apps/effectcraft-web/web/favicon.svg` uses `EffectStrike-logo.svg`.
- **Upstream Auto-Updater Disabled:**
  - `crates/ui-egui/src/updates_ui.rs` defaults `disabled = true` and exposes `EffectcraftApp::disable_updates()`.
  - `apps/effectcraft/src/main.rs` calls `app.disable_updates()`, forces `startup_update_check()` to `false`, and removes the Windows `--finish-update` upstream self-update hook so EffectStrike never downloads or overwrites itself with ArtCraft binaries.
- **User Data & Profile Isolation:**
  - `crates/host/src/app_dirs.rs` isolates per-user config/data to `%APPDATA%\EffectStrike` (Windows), `~/Library/Application Support/EffectStrike` (macOS), and `$XDG_CONFIG_HOME/effectstrike` / `~/.config/effectstrike` (Linux), with `EFFECTSTRIKE_CONFIG_DIR` (fallback `EFFECTCRAFT_CONFIG_DIR`) and portable `EffectStrikeData`.
  - `crates/render/src/disk_cache.rs` isolates the persistent disk cache to `%LOCALAPPDATA%\EffectStrike\Disk Cache` (Windows), `~/Library/Caches/EffectStrike/Disk Cache` (macOS), and `$XDG_CACHE_HOME/effectstrike/disk-cache` / `~/.cache/effectstrike/disk-cache` (Linux).
  - `crates/ui-egui/src/channel.rs` and `apps/effectcraft/src/appimage.rs` use `APP_ID = "org.strike.effectstrike"`.
- **Manifest Licence Boundaries:**
  - Modified first-party crate manifests (`apps/effectcraft/Cargo.toml`, `apps/effectcraft-cli/Cargo.toml`, `crates/engine/Cargo.toml`, `crates/host/Cargo.toml`, `crates/render/Cargo.toml`, `crates/ui-egui/Cargo.toml`) omit `license.workspace = true` so Strike-specific modifications do not assert an unintended blanket grant, while preserving upstream `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, and `ATTRIBUTION.md` for all inherited open-source code and third-party assets.
- **Software DX12 Guard:**
  - `crates/ui-egui/src/app/gpu.rs` preserves the hosted Windows Microsoft Basic Render Driver skip (falls back cleanly to CPU compositing).
