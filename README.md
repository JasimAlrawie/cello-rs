# Cello — Rust + Bevy Engine Rewrite (1:1 Native Port)

A complete 1:1 native Rust rewrite of the p5.js puzzle game **Cello** (originally by `@jasimdev`) using **Bevy 0.15**, stripped down to minimal 2D/UI/audio features and configured for maximum release optimization.

## What Was Preserved 1:1

- **All 50 levels** (`assets/levels/level1.json` – `level50.json`), including every quirk in the original JSON schemas (`[]`, `false`, `null`, `{"weak": bool}`, `{"dir": ...}`).
- **Exact grid & physics timing**: `16 × 9` grid at `64 px/tile` (`1024 × 576`), deterministic **60 Hz `FixedUpdate`** tick loop matching p5.js `frameRate(60)`.
- **Original direction mapping preserved**: In the original `sketch.js`, `dirs.left = (1, 0)` (moves right on screen) and `dirs.right = (-1, 0)` (moves left on screen). `src/constants.rs` (`Dir`) reproduces this exact mapping so all 50 levels play identically.
- **All 12 tile types + Bomb + Bullet**:
  - `stone` (13 random variants from `tileSheet.png` + rotated `crack.png` overlay when `weak: true`)
  - `spikes` (rotating hazard, kills on contact)
  - `win-star` (bobbing goal, advances level + triggers black curtain transition)
  - `key` & `door` (unlocks adjacent door on approach, slides open)
  - `button` & `iron-door` (wall-oriented toggle unlocking all iron doors)
  - `cannon` & `bullet` (fires every 100 ticks; bullets step every 10 ticks, deflect off `dash`, teleport through `portal`, mark empty cells deadly)
  - `dash` (oscillating redirect tile for player & bullets)
  - `trap` (toggles active/hidden every 75 ticks)
  - `bomb-item` & placed `bomb` (100-tick fuse, 11-frame explosion animation, destroys adjacent weak stones)
  - `portal` (dual counter-rotating layers, cyan particle emitter, 50-tick cooldown, teleports player & bullets)
- **All UI screens & audio**: Start menu, 50-level selector, credits screen, top-right mute toggle, HUD counters (`Keys`, `Bombs`, `level`), toast messages (including `<br>` line breaks), win curtain animation, end screen, built-in level editor (`/`), looping `music.mp3`, and all 13 `.wav` sound effects.

## Optimizations

- **Minimal Bevy feature set** (`default-features = false` in `Cargo.toml`): drops 3D/PBR/GLTF/gizmo/animation subsystems for smaller binaries and faster builds.
- **Release profile**: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`.
- **Flat L1-friendly grid**: `[[CellData; 9]; 16]` instead of heap-allocated maps.
- **Zero-lookup hot path**: all textures, atlas layouts, font, and audio handles preloaded into `GameAssets`; all 50 levels parsed once into `LevelBank`.
- **Procedural sprite circles/pixels** for bullets and portal particles keep rendering in the 2D sprite pipeline.

## Controls

| Action | Keys / Mouse |
| --- | --- |
| Move | Arrow Keys or `W`/`A`/`S`/`D` |
| Place Bomb | `Space` |
| Restart Level | `R` |
| Level Selector | `.` |
| Next Level | `N` or Numpad `*` |
| Mute / Unmute | `M` or top-right mute button |
| Toggle Level Editor | `/` (left-click place/rotate, right-click delete, `Ctrl+S` export JSON) |

## Building Locally

### Linux dependencies (Ubuntu/Debian)
```bash
sudo apt-get update && sudo apt-get install -y \
  pkg-config libx11-dev libasound2-dev libudev-dev \
  libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev \
  libfontconfig1-dev g++
```

### Build & Run
```bash
cargo run --release
```

### Run Unit Tests
```bash
cargo test
```

## GitHub Actions CI & Releases

The included `.github/workflows/build.yml` workflow:
1. Runs `cargo check --all-targets` and `cargo test` on Ubuntu.
2. Builds optimized release binaries with `assets/` packaged alongside for **Linux (`x86_64`)**, **Windows (`x86_64`)**, and **macOS (`arm64`)**.
3. Uploads build artifacts on every push/PR and automatically publishes a GitHub Release when pushing a `v*` tag.
