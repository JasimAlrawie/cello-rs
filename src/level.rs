use crate::constants::{Dir, GRID_H, GRID_W, LEVEL_COUNT};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GridPos {
    pub i: usize,
    pub j: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StartPos {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawLevelItem {
    pub name: String,
    pub pos: GridPos,
    #[serde(default)]
    pub param: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LevelData {
    pub start: StartPos,
    pub map: Vec<RawLevelItem>,
    #[serde(default)]
    pub message: Option<String>,
}

/// Resource holding all 50 parsed levels in memory (zero disk I/O during gameplay).
#[derive(Resource, Clone)]
pub struct LevelBank {
    pub levels: Vec<LevelData>,
}

impl LevelBank {
    pub fn load_all() -> Self {
        let mut levels = Vec::with_capacity(LEVEL_COUNT);
        for n in 1..=LEVEL_COUNT {
            let path = format!("assets/levels/level{n}.json");
            let content = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Failed to read {path}: {e}"));
            let parsed: LevelData = serde_json::from_str(&content)
                .unwrap_or_else(|e| panic!("Failed to parse {path}: {e}"));
            levels.push(parsed);
        }
        Self { levels }
    }

    #[inline]
    pub fn get(&self, level_1based: usize) -> Option<&LevelData> {
        level_1based.checked_sub(1).and_then(|i| self.levels.get(i))
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.levels.len()
    }
}

/// Extracts `weak` flag from original `stone` params, which may be:
/// `{"weak": true}`, `{"weak": false}`, `[]`, `false`, or `null`.
pub fn parse_stone_weak(param: &Value) -> bool {
    param
        .get("weak")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Extracts `dir` from original `cannon`, `dash`, or `trap` params.
pub fn parse_dir(param: &Value) -> Dir {
    match param.get("dir").and_then(Value::as_str) {
        Some("up") => Dir::Up,
        Some("left") => Dir::Left,
        Some("down") => Dir::Down,
        Some("right") => Dir::Right,
        _ => Dir::Up,
    }
}

/// Validates that a grid position is within `16x9`.
#[inline]
pub fn in_bounds(i: i32, j: i32) -> Option<(usize, usize)> {
    if i >= 0 && j >= 0 && (i as usize) < GRID_W && (j as usize) < GRID_H {
        Some((i as usize, j as usize))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stone_param_variants() {
        assert!(!parse_stone_weak(&serde_json::json!(null)));
        assert!(!parse_stone_weak(&serde_json::json!([])));
        assert!(!parse_stone_weak(&serde_json::json!(false)));
        assert!(!parse_stone_weak(&serde_json::json!({"weak": false})));
        assert!(parse_stone_weak(&serde_json::json!({"weak": true})));
    }

    #[test]
    fn dir_param_variants() {
        assert_eq!(parse_dir(&serde_json::json!({"dir": "up"})), Dir::Up);
        assert_eq!(parse_dir(&serde_json::json!({"dir": "left"})), Dir::Left);
        assert_eq!(parse_dir(&serde_json::json!({"dir": "down"})), Dir::Down);
        assert_eq!(parse_dir(&serde_json::json!({"dir": "right"})), Dir::Right);
        assert_eq!(parse_dir(&serde_json::json!({})), Dir::Up);
    }

    #[test]
    fn all_50_levels_parse() {
        let bank = LevelBank::load_all();
        assert_eq!(bank.len(), 50);
    }
}
