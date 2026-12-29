<p align="center">
  <a href="https://gerbzz.github.io/EffectStrike/"><strong>EffectStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/EffectStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/EffectStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/EffectStrike/"><img src="assets/branding/EffectStrike-logo.png" width="112" height="112" alt="EffectStrike logo" /></a>
</p>

<h1 align="center">EffectStrike</h1>

<p align="center">
  <strong>Open-source motion graphics and visual effects in Rust. Build layered compositions, import After Effects <code>.aep</code> projects, rotoscope with SAM 2, and render from a native desktop editor or headless CLI.</strong>
</p>

<p align="center">
  Native Rust &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="LICENSE-MIT">MIT</a> / <a href="LICENSE-APACHE">Apache-2.0</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/EffectStrike/actions/workflows/release-windows.yml">Windows releases</a> &nbsp; · &nbsp; <a href="SOURCE_SCOPE.md">Source scope</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/EffectStrike/"><img src="docs/assets/effectstrike-workspace.png" width="100%" alt="EffectStrike native Windows editor showing Project bin, Composition viewer, Properties panel, and Synthetic Smoke timeline" /></a>
</p>

<p align="center">
  <sub>Native 1024×697 editor frame captured on a hosted Windows 2025 runner in <a href="https://github.com/Gerbzz/EffectStrike/actions/runs/40019682910">run 40019682910</a>. <a href="docs/images/effectstrike-editor-windows2025-20261023.provenance.json">Source, hashes, and limits</a>.</sub>
</p>

## Quick start

<p align="center">
  <img src="docs/assets/effectstrike-overview.svg" alt="Compose layered timelines, apply 308 effects and SAM 2 rotoscoping, and render via the queue or CLI." width="100%" />
</p>

1. Download the [latest Windows x64 portable ZIP](https://github.com/Gerbzz/EffectStrike/releases/latest) (`EffectStrike-windows-x64.zip`), verify its SHA-256 hash against `build-manifest.json`, extract it, and open `effectstrike.exe`.
2. **Portable or per-user isolation:** Keep `portable.txt` beside `effectstrike.exe` to store settings, shortcuts, and crash recovery in `EffectStrikeData`. Remove `portable.txt` to isolate data in `%APPDATA%\EffectStrike` (disk cache lives in `%LOCALAPPDATA%\EffectStrike`). Upstream auto-update checks are disabled (`disable_updates()`).
3. **Compose and import:** Create a composition, open the built-in demo (`--demo`), import footage, layered PSD/PSB, SVG/PDF, glTF/OBJ 3D models, Lottie animations, or Adobe After Effects `.aep`/`.aepx` projects with explicit loss reporting.
4. **Automate headlessly:** Run `effectcraft-cli.exe` alongside the desktop app for batch renders, `.ecproj` command execution, and MCP automation.

## Workspace & pipeline captures

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/effectstrike-baseline.png"><img src="docs/assets/effectstrike-baseline.png" width="100%" alt="EffectStrike Windows editor showing baseline multi-layer composition and timeline" /></a>
      <br/><strong>Multi-layer compositions</strong><br/>
      Exact-tick timelines (254.016B ticks/s), 38 blend modes, masks, track mattes, cameras, lights, and 32-bit float compositing.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/effectstrike-blur.png"><img src="docs/assets/effectstrike-blur.png" width="100%" alt="EffectStrike Windows editor showing Gaussian Blur 16 applied to a layer" /></a>
      <br/><strong>308 HDR effects &amp; SAM 2 Roto Brush</strong><br/>
      Stack 308 32-bit float effects (280 GPU-accelerated via wgpu), sandboxed WebAssembly plug-ins, crash-isolated helpers, and optional SAM 2.1 multi-object rotoscoping.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/effectstrike-expression.png"><img src="docs/assets/effectstrike-expression.png" width="100%" alt="EffectStrike Windows editor showing Gaussian Blur plus a JavaScript position expression" /></a>
      <br/><strong>JavaScript expressions &amp; scripting</strong><br/>
      Evaluate After Effects-compatible expressions (<code>value + [0, 20]</code>) and ScriptUI panels through the embedded <code>boa_engine</code> runtime.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/effectstrike-home.png"><img src="docs/assets/effectstrike-home.png" width="100%" alt="EffectStrike Welcome screen with New Composition, Open Demo Project, Import Footage, and New from Template actions" /></a>
      <br/><strong>Native Home, templates &amp; CLI</strong><br/>
      Jump into compositions, demo scenes, or templates in the native egui app, or drive the exact same <code>Session</code> from <code>effectcraft-cli</code> and MCP.
    </td>
  </tr>
</table>

## Development

<details>
<summary><strong>Workspace guide</strong> · Layered Rust crates and applications (<code>v0.27.1</code>)</summary>

| Package | What it does |
| --- | --- |
| [apps/effectcraft](apps/effectcraft) | Native desktop application binary (`effectstrike` / `effectstrike.exe`) with embedded `EffectStrike.ico`, `VERSIONINFO`, and disabled upstream updater. |
| [apps/effectcraft-cli](apps/effectcraft-cli) | Headless CLI (`effectcraft-cli`) for frame/queue rendering, `.ecproj` command execution, and MCP automation. |
| [crates/ui-egui](crates/ui-egui) | Dockable egui desktop workspace, composition viewer, timeline, graph editor, and live control channel. |
| [crates/render](crates/render) & [crates/gpu](crates/gpu) | 32-bit float compositing, masks, 3D layers, persistent disk cache, and wgpu compute shaders with CPU fallback. |
| [crates/effects](crates/effects) | 308 built-in 32-bit float effects (280 GPU-accelerated) with 3,283 parameters. |
| [crates/aep](crates/aep) | Lossless `.aep` / `.aepx` container reader, typed importer, and exporter with explicit loss reporting. |
| [crates/sam2](crates/sam2) & [crates/segment](crates/segment) | Optional user-installed SAM 2.1 Tiny–Large multi-object Roto Brush tracking and face/mask segmentation models. |
| [crates/expr](crates/expr) & [crates/script](crates/script) | Embedded `boa_engine` JavaScript expressions and ScriptUI automation. |
| [crates/plugin](crates/plugin) & [crates/helper-host](crates/helper-host) | Sandboxed `wasmi` WebAssembly effect plug-ins and crash-isolated out-of-process external effect helpers. |
| [crates/media](crates/media), [crates/export](crates/export), [crates/interchange](crates/interchange), [crates/lottie](crates/lottie) | Pure-Rust video/audio codecs (H.264, HEVC, AV1, ProRes, VP9+alpha WebM, EXR/PNG), PSD/SVG/PDF/glTF import, Lottie, and NLE interchange (FCPXML/OTIO/EDL/AAF). |

See [docs/architecture.md](docs/architecture.md) for the complete 30-crate dependency graph and [docs/EFFECTSTRIKE_STATUS.md](docs/EFFECTSTRIKE_STATUS.md) for verification details.

</details>

<details>
<summary><strong>Build and verify from source</strong></summary>

Install Rust 1.95 or newer and the native graphics/windowing dependencies for your platform:

```powershell
git clone -c core.autocrlf=false https://github.com/Gerbzz/EffectStrike.git
cd EffectStrike
$env:EFFECTSTRIKE_REQUIRE_WINRES = "1"
cargo build --locked -p effectcraft -p effectcraft-cli
cargo run --locked -p effectcraft --bin effectstrike -- --demo
cargo run --locked -p effectcraft-cli -- info --empty
```

To verify a downloaded Windows release archive against the release `build-manifest.json`:

```powershell
Get-FileHash .\EffectStrike-windows-x64.zip -Algorithm SHA256
```

</details>

## Project, attribution, and credits

- **Upstream foundation:** Built on [`storytold/effectcraft`](https://github.com/storytold/effectcraft) `v0.27.1` (commit [`7bbc768641a88f9f96b580aa67be86565507f612`](https://github.com/storytold/effectcraft/commit/7bbc768641a88f9f96b580aa67be86565507f612), `+6,320` commits ahead of the initial `0311bdc3` snapshot).
- **Licences & notices:** Original [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE) licences, [NOTICE](NOTICE), and [third-party asset attribution](ATTRIBUTION.md) are preserved. See [SOURCE_SCOPE.md](SOURCE_SCOPE.md) for Strike Suite isolation and replay scope.
- **Release provenance:** Official Windows x64 portable builds run on GitHub-hosted runners via [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) and publish SHA-256 checksums in `build-manifest.json`.

<img src="assets/branding/PWDS-logo.png" alt="PWDS publisher mark" width="110">

EffectStrike is published by ProWebDevSolutions (PWDS / [@Gerbzz](https://github.com/Gerbzz)). Its publisher mark has [separate brand terms](assets/branding/LICENSE-brand.txt). EffectStrike is independent of and not endorsed by ArtCraft.
