<p align="center">
  <img src="assets/branding/EffectStrike-logo.svg" alt="EffectStrike product logo" width="128" height="128">
</p>

# EffectStrike

**Open-source motion graphics and visual effects in Rust.** Build layered compositions, animate properties, import After Effects `.aep` projects, rotoscope with SAM 2, preview frames in a native editor, and render from an automation-friendly CLI.

## Upgrade & Rust Foundation Status

- **Target:** Rust-native motion graphics and visual effects, replayed cleanly onto the latest [`storytold/effectcraft`](https://github.com/storytold/effectcraft) `v0.27.1` foundation (`7bbc768641a88f9f96b580aa67be86565507f612`, `+6,320` commits ahead of the previous `0311bdc3` snapshot).
- **Major capabilities gained in `v0.27.1`:** After Effects `.aep` project import (`crates/aep`), SAM 2 object segmentation / rotoscoping (`crates/sam2`), crash-isolated out-of-process effect helpers (`crates/helper-host`), and shared `storytold/craft-libs` codecs & UI framework.
- **Strike Suite isolation & branding:** Desktop binary named `effectstrike` (`effectstrike.exe` with embedded `EffectStrike.ico` and `VERSIONINFO`), user data isolated to `%APPDATA%\EffectStrike` (Windows) / `~/.config/effectstrike` (Linux) / `~/Library/Application Support/EffectStrike` (macOS), and upstream ArtCraft auto-update checks disabled (`disable_updates()`). See [`SOURCE_SCOPE.md`](SOURCE_SCOPE.md).

![EffectStrike current native editor with a repository-generated synthetic fixture](docs/images/effectstrike-editor-windows2025-20261023.png)

*Unmodified 1024×697 native frame captured on a standard hosted Windows 2025 runner on 23 October 2026 in [successful run 40019682910](https://github.com/Gerbzz/EffectStrike/actions/runs/40019682910), exact source `2ace3b77272434b4ff65635c1025105913f26862`. [Source, hashes and limits](docs/images/effectstrike-editor-windows2025-20261023.provenance.json).*

## Compose and animate

- **Build layered scenes:** compositions, imported footage, `.aep` project import, transforms, timing, masks, and GPU/CPU effects.
- **Animate properties:** keyframes, timeline and graph editor, expressions, cameras, lights, and SAM 2 rotoscoping.
- **Render and automate:** render queue, headless CLI (`effectcraft-cli`), MCP server, and `.ecproj` format compatibility.

## Build from source

Install Rust 1.95 or newer and the native graphics/windowing dependencies for your platform:

```sh
git clone -c core.autocrlf=false https://github.com/Gerbzz/EffectStrike.git
cd EffectStrike
cargo build --locked -p effectcraft -p effectcraft-cli
cargo run --locked -p effectcraft --bin effectstrike -- --demo
cargo run --locked -p effectcraft-cli -- info --empty
```

See [docs/EFFECTSTRIKE_STATUS.md](docs/EFFECTSTRIKE_STATUS.md) and [SOURCE_SCOPE.md](SOURCE_SCOPE.md) for verification details and scope.

## Project and credits

The upstream foundation is pinned to [EffectCraft commit `7bbc768641a88f9f96b580aa67be86565507f612`](https://github.com/storytold/effectcraft/commit/7bbc768641a88f9f96b580aa67be86565507f612) (`v0.27.1`). Original [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE) licences, [NOTICE](NOTICE), and [asset attribution](ATTRIBUTION.md) are preserved.

<img src="assets/branding/PWDS-logo.png" alt="PWDS publisher mark" width="110">

EffectStrike is published by PWDS. Its publisher mark has [separate brand terms](assets/branding/LICENSE-brand.txt). EffectStrike is independent of and not endorsed by ArtCraft.
