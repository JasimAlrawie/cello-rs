use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, PI};

/// Grid dimensions (exact match to original `sketch.js`: [W, H] = [16, 9], res = 64).
pub const GRID_W: usize = 16;
pub const GRID_H: usize = 9;
pub const TILE_SIZE: f32 = 64.0;
pub const WORLD_W: f32 = GRID_W as f32 * TILE_SIZE; // 1024.0
pub const WORLD_H: f32 = GRID_H as f32 * TILE_SIZE; // 576.0

/// Exact timing constants (measured in 60 Hz fixed ticks).
pub const FIXED_HZ: f64 = 60.0;
pub const LEVEL_COUNT: usize = 50;
pub const MAX_WIN_ANIM: i32 = 50;
pub const MOVE_INTERVAL: u64 = 10;
pub const BULLET_STEP_INTERVAL: u64 = 10;
pub const CANNON_FIRE_RATE: u32 = 100;
pub const TRAP_TOGGLE_TICKS: u32 = 75;
pub const BOMB_FUSE_TICKS: i32 = 100;
pub const BOMB_EXPLOSION_START_TICKS: i32 = 24;
pub const PORTAL_COOLDOWN_TICKS: u32 = 50;
pub const PORTAL_PARTICLE_LIFE: u32 = 25;
pub const TOAST_DELAY_SECS: f32 = 1.0;
pub const TOAST_HOLD_SECS: f32 = 2.0;
pub const TOAST_FADE_SECS: f32 = 1.0;

/// Z-layer ordering (back to front).
pub const Z_BACKGROUND: f32 = 0.0;
pub const Z_TILE: f32 = 10.0;
pub const Z_TILE_OVERLAY: f32 = 12.0;
pub const Z_PARTICLE: f32 = 15.0;
pub const Z_BULLET: f32 = 20.0;
pub const Z_PLAYER: f32 = 30.0;
pub const Z_DEBUG: f32 = 40.0;

/// Original palette from `sketch.js` and `style.css`.
pub const COLOR_MAIN: Color = Color::srgb(0x3f as f32 / 255.0, 0xab as f32 / 255.0, 0x9b as f32 / 255.0);
pub const COLOR_ACCENT: Color = Color::srgb(0xce as f32 / 255.0, 0xe5 as f32 / 255.0, 0xd0 as f32 / 255.0);
pub const COLOR_CREAM_BG: Color = Color::srgb(0xf3 as f32 / 255.0, 0xf0 as f32 / 255.0, 0xd7 as f32 / 255.0);

/// Convert grid coordinates `(gx, gy)` (top-left origin, Y down) to Bevy world coordinates (center origin, Y up).
#[inline]
pub fn grid_to_world(gx: f32, gy: f32) -> Vec2 {
    Vec2::new(
        (gx + 0.5) * TILE_SIZE - WORLD_W * 0.5,
        WORLD_H * 0.5 - (gy + 0.5) * TILE_SIZE,
    )
}

/// Convert Bevy world coordinates back to integer grid cell if inside `[0..GRID_W, 0..GRID_H)`.
#[inline]
pub fn world_to_grid(pos: Vec2) -> Option<(usize, usize)> {
    let fx = (pos.x + WORLD_W * 0.5) / TILE_SIZE;
    let fy = (WORLD_H * 0.5 - pos.y) / TILE_SIZE;
    if fx < 0.0 || fy < 0.0 {
        return None;
    }
    let gx = fx as usize;
    let gy = fy as usize;
    if gx < GRID_W && gy < GRID_H {
        Some((gx, gy))
    } else {
        None
    }
}

/// Direction names exactly as stored in `level*.json`.
///
/// NOTE — 1:1 Fidelity with original `sketch.js`:
/// ```js
/// let dirs = {
///     up:    new Vector(0, -1),
///     left:  new Vector(1, 0),   // moves RIGHT on screen!
///     down:  new Vector(0, 1),
///     right: new Vector(-1, 0),  // moves LEFT on screen!
/// }
/// ```
/// Every `cannon`, `dash`, and `trap` in `level1.json..level50.json` relies on this exact mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dir {
    #[default]
    Up,
    Left,
    Down,
    Right,
}

impl Dir {
    /// Grid step `(di, dj)` matching original `dirs[name]`.
    #[inline]
    pub const fn grid_delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Left => (1, 0),
            Dir::Down => (0, 1),
            Dir::Right => (-1, 0),
        }
    }

    /// Bevy Z-rotation (CCW radians, Y-up) matching p5.js `rotate(dirs[dir].heading())` (CW radians, Y-down).
    #[inline]
    pub const fn bevy_rotation(self) -> f32 {
        match self {
            Dir::Up => FRAC_PI_2,
            Dir::Left => 0.0,
            Dir::Down => -FRAC_PI_2,
            Dir::Right => PI,
        }
    }

    /// Cycle order matching `rotaTile.js`: `["up", "left", "down", "right"]`.
    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Dir::Up => Dir::Left,
            Dir::Left => Dir::Down,
            Dir::Down => Dir::Right,
            Dir::Right => Dir::Up,
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Dir::Up => "up",
            Dir::Left => "left",
            Dir::Down => "down",
            Dir::Right => "right",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_roundtrip() {
        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                let w = grid_to_world(gx as f32, gy as f32);
                assert_eq!(world_to_grid(w), Some((gx, gy)));
            }
        }
    }

    #[test]
    fn original_dir_mapping() {
        assert_eq!(Dir::Up.grid_delta(), (0, -1));
        assert_eq!(Dir::Left.grid_delta(), (1, 0));
        assert_eq!(Dir::Down.grid_delta(), (0, 1));
        assert_eq!(Dir::Right.grid_delta(), (-1, 0));
    }
}
