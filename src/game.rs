use crate::assets::GameAssets;
use crate::audio::{play_sfx, AudioState};
use crate::constants::*;
use crate::level::{in_bounds, parse_dir, parse_stone_weak, LevelBank};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rand::seq::SliceRandom;
use rand::Rng;
use std::f32::consts::{FRAC_PI_2, PI};

/// High-level screen state.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    StartMenu,
    LevelSelector,
    Credits,
    Playing,
    EndScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileKind {
    Stone { weak: bool },
    Spikes,
    WinStar,
    Key,
    Door { unlocked: bool },
    IronDoor { unlocked: bool },
    Button { pressed: bool },
    Cannon { dir: Dir },
    Dash { dir: Dir },
    Trap { dir: Dir, on: bool },
    BombItem,
    Bomb,
    Portal,
}

impl TileKind {
    pub fn is_solid(&self) -> bool {
        match self {
            TileKind::Stone { .. } | TileKind::Cannon { .. } => true,
            TileKind::Door { unlocked } | TileKind::IronDoor { unlocked } => !*unlocked,
            _ => false,
        }
    }

    pub fn json_name(&self) -> &'static str {
        match self {
            TileKind::Stone { .. } => "stone",
            TileKind::Spikes => "spikes",
            TileKind::WinStar => "win-star",
            TileKind::Key => "key",
            TileKind::Door { .. } => "door",
            TileKind::IronDoor { .. } => "iron-door",
            TileKind::Button { .. } => "button",
            TileKind::Cannon { .. } => "cannon",
            TileKind::Dash { .. } => "dash",
            TileKind::Trap { .. } => "trap",
            TileKind::BombItem => "bomb-item",
            TileKind::Bomb => "bomb",
            TileKind::Portal => "portal",
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct CellData {
    pub entity: Option<Entity>,
    pub kind: Option<TileKind>,
    pub deadly_count: u16,
}

impl CellData {
    #[inline]
    pub fn is_solid(&self) -> bool {
        self.kind.is_some_and(|k| k.is_solid())
    }

    #[inline]
    pub fn is_deadly(&self) -> bool {
        self.deadly_count > 0
    }
}

/// Flat stack-allocated 16x9 grid (L1-cache friendly, zero heap allocation).
#[derive(Resource)]
pub struct CellGrid {
    pub cells: [[CellData; GRID_H]; GRID_W],
}

impl Default for CellGrid {
    fn default() -> Self {
        Self {
            cells: [[CellData::default(); GRID_H]; GRID_W],
        }
    }
}

impl CellGrid {
    pub fn clear(&mut self) {
        self.cells = [[CellData::default(); GRID_H]; GRID_W];
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> &CellData {
        &self.cells[x][y]
    }

    #[inline]
    pub fn get_mut(&mut self, x: usize, y: usize) -> &mut CellData {
        &mut self.cells[x][y]
    }

    #[inline]
    pub fn adj(&self, x: usize, y: usize, dx: i32, dy: i32) -> Option<((usize, usize), &CellData)> {
        let (nx, ny) = in_bounds(x as i32 + dx, y as i32 + dy)?;
        Some(((nx, ny), &self.cells[nx][ny]))
    }
}

/// Toast notification matching original CSS `.msg` animation:
/// 1s delay -> appears -> holds 2s -> rises & fades out over 1s.
#[derive(Debug, Clone)]
pub struct ToastState {
    pub text: String,
    pub elapsed: f32,
}

#[derive(Resource)]
pub struct GameState {
    pub level: usize,
    pub play: bool,
    pub editor_mode: bool,
    pub editor_tool: &'static str,
    pub start_point_set: bool,
    pub start_point: (usize, usize),
    pub button_pressed: bool,
    pub win_anim: i32,
    pub frame_count: u64,
    pub collide_sfx_timer: Option<f32>,
    pub toast: Option<ToastState>,
    pub pending_load: Option<usize>,
    pub pending_next_level: bool,
    pub pending_restart: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            level: 1,
            play: false,
            editor_mode: false,
            editor_tool: "stone",
            start_point_set: false,
            start_point: (1, 1),
            button_pressed: false,
            win_anim: 0,
            frame_count: 0,
            collide_sfx_timer: None,
            toast: None,
            pending_load: None,
            pending_next_level: false,
            pending_restart: false,
        }
    }
}

/// Runtime white circle texture handle for bullets & debug shapes (keeps everything in sprite batch).
#[derive(Resource)]
pub struct ProceduralSprites {
    pub bullet_circle: Handle<Image>,
    pub particle_pixel: Handle<Image>,
}

impl FromWorld for ProceduralSprites {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();

        // 16x16 crisp white circle for cannon bullets (rendered at 14x14).
        let size = 16usize;
        let mut data = vec![0u8; size * size * 4];
        let center = (size as f32 - 1.0) * 0.5;
        let radius = 7.2f32;
        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 - center;
                let dy = y as f32 - center;
                let idx = (y * size + x) * 4;
                if dx * dx + dy * dy <= radius * radius {
                    data[idx] = 255;
                    data[idx + 1] = 255;
                    data[idx + 2] = 255;
                    data[idx + 3] = 255;
                }
            }
        }
        let bullet_img = Image::new(
            Extent3d {
                width: size as u32,
                height: size as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        let bullet_circle = images.add(bullet_img);

        // 2x2 cyan pixel for portal particles.
        let pdata = vec![0u8, 255, 255, 255].repeat(4);
        let p_img = Image::new(
            Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pdata,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        let particle_pixel = images.add(p_img);

        Self {
            bullet_circle,
            particle_pixel,
        }
    }
}

/// Marker for all entities belonging to the currently loaded level (cleared on reload).
#[derive(Component)]
pub struct LevelEntity;

/// Marker for the player entity.
#[derive(Component)]
pub struct PlayerEntity {
    pub grid_x: usize,
    pub grid_y: usize,
    pub pos: Vec2,
    pub dir: (i32, i32),
    pub keys: u32,
    pub bombs: u32,
}

/// Marker for the background sprite so we can hide it on EndScreen.
#[derive(Component)]
pub struct BackgroundSprite;

/// Marker for the editor start-point indicator circle.
#[derive(Component)]
pub struct StartPointMarker;

/// Per-tile components.
#[derive(Component)]
pub struct TileCell {
    pub gx: usize,
    pub gy: usize,
}

#[derive(Component)]
pub struct SpikeTile {
    pub timer: f32,
}

#[derive(Component)]
pub struct WinStarTile;

#[derive(Component)]
pub struct KeyTile;

#[derive(Component)]
pub struct BombItemTile;

#[derive(Component)]
pub struct DoorTile {
    pub unlocked: bool,
    pub open_offset: f32,
    pub base_pos: Vec2,
    pub rotated: bool,
}

#[derive(Component)]
pub struct IronDoorTile {
    pub unlocked: bool,
    pub open_offset: f32,
    pub base_pos: Vec2,
    pub rotated: bool,
}

#[derive(Component)]
pub struct ButtonTile {
    pub pressed: bool,
}

#[derive(Component)]
pub struct CannonTile {
    pub dir: Dir,
    pub timer: u32,
}

#[derive(Component)]
pub struct DashTile {
    pub dir: Dir,
    pub base_pos: Vec2,
}

#[derive(Component)]
pub struct TrapTile {
    pub timer: u32,
    pub on: bool,
}

#[derive(Component)]
pub struct BombTile {
    pub timer: i32,
    pub boom_frame: usize,
}

#[derive(Component)]
pub struct PortalTile {
    pub timer: f32,
    pub cooldown: u32,
}

#[derive(Component)]
pub struct PortalInnerLayer {
    pub parent_portal: Entity,
}

#[derive(Component)]
pub struct PortalParticle {
    pub vel: Vec2,
    pub life: u32,
}

#[derive(Component)]
pub struct BulletEntity {
    pub gx: usize,
    pub gy: usize,
    pub pos: Vec2,
    pub dir: (i32, i32),
}

pub fn setup_world(mut commands: Commands, assets: Res<GameAssets>, proc_sprites: Res<ProceduralSprites>) {
    commands.spawn(Camera2d);

    // Background image stretched to exact 1024x576 game area.
    commands.spawn((
        BackgroundSprite,
        Sprite {
            image: assets.background.clone(),
            custom_size: Some(Vec2::new(WORLD_W, WORLD_H)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, Z_BACKGROUND),
        Visibility::Hidden,
    ));

    // Player sprite entity.
    let start_world = grid_to_world(1.0, 1.0);
    commands.spawn((
        PlayerEntity {
            grid_x: 1,
            grid_y: 1,
            pos: start_world,
            dir: (0, 0),
            keys: 0,
            bombs: 0,
        },
        Sprite {
            image: assets.player.clone(),
            custom_size: Some(Vec2::splat(TILE_SIZE)),
            ..default()
        },
        Transform::from_xyz(start_world.x, start_world.y, Z_PLAYER),
        Visibility::Hidden,
    ));

    // Editor start-point indicator (visible only in editor mode).
    commands.spawn((
        StartPointMarker,
        Sprite {
            image: proc_sprites.bullet_circle.clone(),
            color: Color::srgba(1.0, 1.0, 1.0, 0.65),
            custom_size: Some(Vec2::splat(TILE_SIZE * 0.5)),
            ..default()
        },
        Transform::from_xyz(start_world.x, start_world.y, Z_DEBUG),
        Visibility::Hidden,
    ));
}

pub fn spawn_tile(
    commands: &mut Commands,
    assets: &GameAssets,
    grid: &mut CellGrid,
    gx: usize,
    gy: usize,
    kind: TileKind,
) -> Entity {
    let mut rng = rand::thread_rng();
    let world_pos = grid_to_world(gx as f32, gy as f32);

    let entity = match kind {
        TileKind::Stone { weak } => {
            let atlas_idx = *assets
                .stone_indices
                .choose(&mut rng)
                .unwrap_or(&1);
            let e = commands
                .spawn((
                    LevelEntity,
                    TileCell { gx, gy },
                    Sprite {
                        image: assets.tile_sheet.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: assets.tile_sheet_layout.clone(),
                            index: atlas_idx,
                        }),
                        custom_size: Some(Vec2::splat(TILE_SIZE)),
                        ..default()
                    },
                    Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
                ))
                .id();
            if weak {
                let rot = rng.gen_range(-PI..PI);
                let crack = commands
                    .spawn((
                        LevelEntity,
                        Sprite {
                            image: assets.crack.clone(),
                            custom_size: Some(Vec2::splat(TILE_SIZE * 0.8)),
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.0, Z_TILE_OVERLAY - Z_TILE)
                            .with_rotation(Quat::from_rotation_z(rot)),
                    ))
                    .id();
                commands.entity(e).add_child(crack);
            }
            e
        }
        TileKind::Spikes => {
            let timer = rng.gen_range(-PI..PI);
            commands
                .spawn((
                    LevelEntity,
                    TileCell { gx, gy },
                    SpikeTile { timer },
                    Sprite {
                        image: assets.tile_sheet.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: assets.tile_sheet_layout.clone(),
                            index: assets.spikes_index,
                        }),
                        custom_size: Some(Vec2::splat(TILE_SIZE)),
                        ..default()
                    },
                    Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
                ))
                .id()
        }
        TileKind::WinStar => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                WinStarTile,
                Sprite {
                    image: assets.winstar.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::Key => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                KeyTile,
                Sprite {
                    image: assets.key.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::Door { unlocked } => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                DoorTile {
                    unlocked,
                    open_offset: 0.0,
                    base_pos: world_pos,
                    rotated: false,
                },
                Sprite {
                    image: assets.door.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::IronDoor { unlocked } => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                IronDoorTile {
                    unlocked,
                    open_offset: 0.0,
                    base_pos: world_pos,
                    rotated: false,
                },
                Sprite {
                    image: assets.irondoor.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::Button { pressed } => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                ButtonTile { pressed },
                Sprite {
                    image: assets.button_sheet.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: assets.button_layout.clone(),
                        index: usize::from(pressed),
                    }),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::Cannon { dir } => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                CannonTile { dir, timer: 0 },
                Sprite {
                    image: assets.cannon.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE)
                    .with_rotation(Quat::from_rotation_z(dir.bevy_rotation())),
            ))
            .id(),
        TileKind::Dash { dir } => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                DashTile {
                    dir,
                    base_pos: world_pos,
                },
                Sprite {
                    image: assets.dash.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE)
                    .with_rotation(Quat::from_rotation_z(dir.bevy_rotation())),
            ))
            .id(),
        TileKind::Trap { dir, on } => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                TrapTile { timer: 0, on },
                Sprite {
                    image: assets.trap.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE)
                    .with_rotation(Quat::from_rotation_z(dir.bevy_rotation())),
                if on {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                },
            ))
            .id(),
        TileKind::BombItem => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                BombItemTile,
                Sprite {
                    image: assets.bomb.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE * 0.5)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::Bomb => commands
            .spawn((
                LevelEntity,
                TileCell { gx, gy },
                BombTile {
                    timer: BOMB_FUSE_TICKS,
                    boom_frame: 0,
                },
                Sprite {
                    image: assets.bomb.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
            ))
            .id(),
        TileKind::Portal => {
            let outer = commands
                .spawn((
                    LevelEntity,
                    TileCell { gx, gy },
                    PortalTile {
                        timer: 0.0,
                        cooldown: 0,
                    },
                    Sprite {
                        image: assets.portal_sheet.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: assets.portal_layout.clone(),
                            index: 0,
                        }),
                        custom_size: Some(Vec2::splat(TILE_SIZE)),
                        ..default()
                    },
                    Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE),
                ))
                .id();
            commands.spawn((
                LevelEntity,
                PortalInnerLayer {
                    parent_portal: outer,
                },
                Sprite {
                    image: assets.portal_sheet.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: assets.portal_layout.clone(),
                        index: 1,
                    }),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, Z_TILE + 0.5),
            ));
            outer
        }
    };

    let cell = grid.get_mut(gx, gy);
    cell.entity = Some(entity);
    cell.kind = Some(kind);
    entity
}

/// Computes wall-aligned rotation for `door`, `iron-door`, and `button` tiles.
pub fn orient_adjacent_tiles(
    grid: Res<CellGrid>,
    mut doors: Query<(&TileCell, &mut DoorTile, &mut Transform), (Without<IronDoorTile>, Without<ButtonTile>)>,
    mut iron_doors: Query<(&TileCell, &mut IronDoorTile, &mut Transform), (Without<DoorTile>, Without<ButtonTile>)>,
    mut buttons: Query<(&TileCell, &mut Transform), (With<ButtonTile>, Without<DoorTile>, Without<IronDoorTile>)>,
) {
    for (tc, mut door, mut tf) in &mut doors {
        let solid_below = grid.adj(tc.gx, tc.gy, 0, 1).is_some_and(|(_, c)| c.is_solid());
        door.rotated = !solid_below;
        tf.rotation = if solid_below {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_z(-FRAC_PI_2)
        };
    }

    for (tc, mut idoor, mut tf) in &mut iron_doors {
        let solid_below = grid.adj(tc.gx, tc.gy, 0, 1).is_some_and(|(_, c)| c.is_solid());
        idoor.rotated = !solid_below;
        tf.rotation = if solid_below {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_z(-FRAC_PI_2)
        };
    }

    for (tc, mut tf) in &mut buttons {
        let rot = if grid.adj(tc.gx, tc.gy, 0, 1).is_some_and(|(_, c)| c.is_solid()) {
            0.0
        } else if grid.adj(tc.gx, tc.gy, 0, -1).is_some_and(|(_, c)| c.is_solid()) {
            PI
        } else if grid.adj(tc.gx, tc.gy, 1, 0).is_some_and(|(_, c)| c.is_solid()) {
            FRAC_PI_2
        } else if grid.adj(tc.gx, tc.gy, -1, 0).is_some_and(|(_, c)| c.is_solid()) {
            -FRAC_PI_2
        } else {
            0.0
        };
        tf.rotation = Quat::from_rotation_z(rot);
    }
}

/// Processes `pending_load`, `pending_next_level`, and `pending_restart`.
pub fn process_level_requests(
    mut commands: Commands,
    level_bank: Res<LevelBank>,
    assets: Res<GameAssets>,
    mut gs: ResMut<GameState>,
    mut grid: ResMut<CellGrid>,
    mut next_app_state: ResMut<NextState<AppState>>,
    level_entities: Query<Entity, With<LevelEntity>>,
    mut player_q: Query<(&mut PlayerEntity, &mut Transform, &mut Visibility), (Without<BackgroundSprite>, Without<StartPointMarker>)>,
    mut bg_q: Query<&mut Visibility, (With<BackgroundSprite>, Without<PlayerEntity>, Without<StartPointMarker>)>,
) {
    if gs.pending_next_level {
        gs.pending_next_level = false;
        gs.play = false;
        if gs.level < level_bank.len() {
            let next_n = gs.level + 1;
            gs.pending_load = Some(next_n);
        } else {
            // Reached the end of all 50 levels!
            for e in &level_entities {
                commands.entity(e).despawn_recursive();
            }
            grid.clear();
            for mut vis in &mut bg_q {
                *vis = Visibility::Hidden;
            }
            next_app_state.set(AppState::EndScreen);
            return;
        }
    }

    if gs.pending_restart {
        gs.pending_restart = false;
        gs.win_anim = MAX_WIN_ANIM;
        gs.pending_load = Some(gs.level);
    }

    let Some(target_level) = gs.pending_load.take() else {
        return;
    };
    let Some(data) = level_bank.get(target_level) else {
        return;
    };

    // Despawn all entities from previous level.
    for e in &level_entities {
        commands.entity(e).despawn_recursive();
    }
    grid.clear();

    gs.level = target_level;
    gs.button_pressed = false;
    gs.collide_sfx_timer = None;
    gs.start_point = (
        data.start.x.min(GRID_W - 1),
        data.start.y.min(GRID_H - 1),
    );

    if let Ok((mut player, mut tf, mut vis)) = player_q.get_single_mut() {
        let wp = grid_to_world(gs.start_point.0 as f32, gs.start_point.1 as f32);
        player.grid_x = gs.start_point.0;
        player.grid_y = gs.start_point.1;
        player.pos = wp;
        player.dir = (0, 0);
        player.keys = 0;
        player.bombs = 0;
        tf.translation = wp.extend(Z_PLAYER);
        *vis = Visibility::Visible;
    }

    for mut vis in &mut bg_q {
        *vis = Visibility::Visible;
    }

    for item in &data.map {
        if item.pos.i >= GRID_W || item.pos.j >= GRID_H {
            continue;
        }
        let kind = match item.name.as_str() {
            "stone" => TileKind::Stone {
                weak: parse_stone_weak(&item.param),
            },
            "spikes" => TileKind::Spikes,
            "win-star" => TileKind::WinStar,
            "key" => TileKind::Key,
            "door" => TileKind::Door { unlocked: false },
            "iron-door" => TileKind::IronDoor { unlocked: false },
            "button" => TileKind::Button { pressed: false },
            "cannon" => TileKind::Cannon {
                dir: parse_dir(&item.param),
            },
            "dash" => TileKind::Dash {
                dir: parse_dir(&item.param),
            },
            "trap" => TileKind::Trap {
                dir: parse_dir(&item.param),
                on: true,
            },
            "bomb-item" => TileKind::BombItem,
            "portal" => TileKind::Portal,
            _ => continue,
        };
        spawn_tile(&mut commands, &assets, &mut grid, item.pos.i, item.pos.j, kind);
    }

    gs.play = true;
    gs.toast = data.message.as_ref().filter(|m| !m.trim().is_empty()).map(|m| {
        ToastState {
            text: m.replace("<br>", "\n"),
            elapsed: 0.0,
        }
    });
}

/// Handles keyboard input matching original `keyPressed()` + WASD convenience aliases.
pub fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    audio: Res<AudioState>,
    level_bank: Res<LevelBank>,
    mut gs: ResMut<GameState>,
    mut grid: ResMut<CellGrid>,
    mut next_state: ResMut<NextState<AppState>>,
    mut player_q: Query<&mut PlayerEntity>,
) {
    if keys.just_pressed(KeyCode::Slash) {
        gs.editor_mode = !gs.editor_mode;
    }
    if keys.just_pressed(KeyCode::Period) {
        next_state.set(AppState::LevelSelector);
        return;
    }
    if keys.just_pressed(KeyCode::KeyN) || keys.just_pressed(KeyCode::NumpadMultiply) {
        gs.pending_next_level = true;
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        gs.pending_restart = true;
        return;
    }

    let Ok(mut player) = player_q.get_single_mut() else {
        return;
    };

    // Place bomb with Space.
    if keys.just_pressed(KeyCode::Space) {
        if player.bombs > 0 && grid.get(player.grid_x, player.grid_y).kind.is_none() {
            spawn_tile(
                &mut commands,
                &assets,
                &mut grid,
                player.grid_x,
                player.grid_y,
                TileKind::Bomb,
            );
            player.bombs -= 1;
        }
    }

    let ctrl_held = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);

    // Export current level JSON with Ctrl+S while in editor mode.
    if gs.editor_mode && ctrl_held && keys.just_pressed(KeyCode::KeyS) {
        export_level_json(&gs, &grid, &level_bank);
        return;
    }

    // Directional input (Arrow keys + WASD).
    let req_dir = if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        Some((0, -1))
    } else if keys.just_pressed(KeyCode::ArrowDown) || (!ctrl_held && keys.just_pressed(KeyCode::KeyS)) {
        Some((0, 1))
    } else if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        Some((-1, 0))
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        Some((1, 0))
    } else {
        None
    };

    if let Some((dx, dy)) = req_dir {
        play_sfx(&mut commands, &audio, assets.sfx_move.clone());
        let adj_solid = grid
            .adj(player.grid_x, player.grid_y, dx, dy)
            .is_some_and(|(_, c)| c.is_solid());
        if adj_solid {
            player.dir = (0, 0);
        } else {
            player.dir = (dx, dy);
        }
    }
}

/// Editor mouse placement/rotation/deletion (mirrors original `mousePressed()`).
pub fn handle_editor_mouse(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut gs: ResMut<GameState>,
    mut grid: ResMut<CellGrid>,
    mut player_q: Query<(&mut PlayerEntity, &mut Transform)>,
) {
    if !gs.editor_mode {
        return;
    }
    let left = mouse_buttons.just_pressed(MouseButton::Left);
    let right = mouse_buttons.just_pressed(MouseButton::Right);
    if !left && !right {
        return;
    }

    let Ok(window) = windows.get_single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok((camera, cam_tf)) = camera_q.get_single() else {
        return;
    };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else {
        return;
    };
    let Some((gx, gy)) = world_to_grid(world_pos) else {
        return;
    };

    if right {
        if let Some(e) = grid.get_mut(gx, gy).entity.take() {
            commands.entity(e).despawn_recursive();
            grid.get_mut(gx, gy).kind = None;
        }
        return;
    }

    if gs.start_point_set {
        if grid.get(gx, gy).kind.is_none() {
            gs.start_point = (gx, gy);
            gs.start_point_set = false;
            if let Ok((mut player, mut tf)) = player_q.get_single_mut() {
                player.grid_x = gx;
                player.grid_y = gy;
                let wp = grid_to_world(gx as f32, gy as f32);
                player.pos = wp;
                tf.translation = wp.extend(Z_PLAYER);
            }
        }
        return;
    }

    if let Some(existing_kind) = grid.get(gx, gy).kind {
        // Click rotates stateful tiles (matches original `cell.slot.click()`).
        let rotated = match existing_kind {
            TileKind::Stone { weak } => Some(TileKind::Stone { weak: !weak }),
            TileKind::Cannon { dir } => Some(TileKind::Cannon { dir: dir.next() }),
            TileKind::Dash { dir } => Some(TileKind::Dash { dir: dir.next() }),
            TileKind::Trap { dir, on } => Some(TileKind::Trap {
                dir: dir.next(),
                on,
            }),
            _ => None,
        };
        if let Some(new_kind) = rotated {
            if let Some(e) = grid.get_mut(gx, gy).entity.take() {
                commands.entity(e).despawn_recursive();
            }
            spawn_tile(&mut commands, &assets, &mut grid, gx, gy, new_kind);
        }
    } else {
        let new_kind = match gs.editor_tool {
            "dash" => TileKind::Dash { dir: Dir::Up },
            "win-star" => TileKind::WinStar,
            "cannon" => TileKind::Cannon { dir: Dir::Up },
            "stone" => TileKind::Stone { weak: false },
            "door" => TileKind::Door { unlocked: false },
            "spikes" => TileKind::Spikes,
            "key" => TileKind::Key,
            "button" => TileKind::Button { pressed: false },
            "iron-door" => TileKind::IronDoor { unlocked: false },
            "bomb-item" => TileKind::BombItem,
            "trap" => TileKind::Trap {
                dir: Dir::Up,
                on: true,
            },
            "portal" => TileKind::Portal,
            _ => TileKind::Stone { weak: false },
        };
        spawn_tile(&mut commands, &assets, &mut grid, gx, gy, new_kind);
    }
}

fn export_level_json(gs: &GameState, grid: &CellGrid, _bank: &LevelBank) {
    let mut map = Vec::new();
    for i in 0..GRID_W {
        for j in 0..GRID_H {
            if let Some(kind) = grid.get(i, j).kind {
                let param = match kind {
                    TileKind::Stone { weak } => serde_json::json!({ "weak": weak }),
                    TileKind::Cannon { dir }
                    | TileKind::Dash { dir }
                    | TileKind::Trap { dir, .. } => serde_json::json!({ "dir": dir.as_str() }),
                    _ => serde_json::json!({}),
                };
                map.push(serde_json::json!({
                    "name": kind.json_name(),
                    "pos": { "i": i, "j": j },
                    "param": param,
                }));
            }
        }
    }
    let level = serde_json::json!({
        "start": { "x": gs.start_point.0, "y": gs.start_point.1 },
        "map": map,
        "message": ""
    });
    let filename = format!("exported_level{}.json", gs.level);
    if let Ok(json_str) = serde_json::to_string_pretty(&level) {
        let _ = std::fs::write(&filename, json_str);
        info!("Exported current level to {filename}");
    }
}

/// Core 60 Hz deterministic fixed-step simulation matching original `p5.js` `frameRate(60)`.
pub fn fixed_tick_simulation(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    assets: Res<GameAssets>,
    proc_sprites: Res<ProceduralSprites>,
    audio: Res<AudioState>,
    mut gs: ResMut<GameState>,
    mut grid: ResMut<CellGrid>,
    mut player_q: Query<(&mut PlayerEntity, &mut Transform, &mut Sprite), (Without<CannonTile>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut cannons: Query<(&TileCell, &mut CannonTile)>,
    mut bullets: Query<(Entity, &mut BulletEntity, &mut Transform), (Without<PlayerEntity>, Without<CannonTile>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut spikes: Query<(&mut SpikeTile, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut winstars: Query<(&TileCell, &mut Transform), (With<WinStarTile>, Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut keys_q: Query<(&TileCell, &mut Transform), (With<KeyTile>, Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut bomb_items: Query<(&TileCell, &mut Transform), (With<BombItemTile>, Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut doors: Query<(&TileCell, &mut DoorTile, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut iron_doors: Query<(&TileCell, &mut IronDoorTile, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut buttons: Query<(&TileCell, &mut ButtonTile, &mut Sprite), (Without<PlayerEntity>, Without<BombTile>)>,
    mut dashes: Query<(&DashTile, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut traps: Query<(&TileCell, &mut TrapTile, &mut Visibility), (Without<PlayerEntity>, Without<StartPointMarker>)>,
    mut bombs: Query<(Entity, &TileCell, &mut BombTile, &mut Sprite), (Without<PlayerEntity>, Without<ButtonTile>)>,
    mut portals: Query<(Entity, &TileCell, &mut PortalTile, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalInnerLayer>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut portal_inners: Query<(Entity, &PortalInnerLayer, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalParticle>, Without<StartPointMarker>)>,
    mut particles: Query<(Entity, &mut PortalParticle, &mut Transform), (Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<TrapTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<StartPointMarker>)>,
    mut start_marker_q: Query<(&mut Transform, &mut Visibility), (With<StartPointMarker>, Without<TrapTile>, Without<PlayerEntity>, Without<BulletEntity>, Without<SpikeTile>, Without<WinStarTile>, Without<KeyTile>, Without<BombItemTile>, Without<DoorTile>, Without<IronDoorTile>, Without<DashTile>, Without<BombTile>, Without<PortalTile>, Without<PortalInnerLayer>, Without<PortalParticle>)>,
) {
    let dt = time.delta_secs();
    let fc = gs.frame_count;
    gs.frame_count = fc.wrapping_add(1);

    // Update toast timer.
    if let Some(ref mut toast) = gs.toast {
        toast.elapsed += dt;
        if toast.elapsed >= TOAST_DELAY_SECS + TOAST_HOLD_SECS + TOAST_FADE_SECS {
            gs.toast = None;
        }
    }

    // Win curtain countdown.
    if gs.win_anim > 0 {
        gs.win_anim -= 1;
    }

    // Delayed collide sound (matches `setTimeout(..., 25)`).
    if let Some(ref mut rem) = gs.collide_sfx_timer {
        *rem -= dt;
        if *rem <= 0.0 {
            gs.collide_sfx_timer = None;
            play_sfx(&mut commands, &audio, assets.sfx_collide.clone());
        }
    }

    // Update editor start-point marker visibility & position.
    if let Ok((mut sm_tf, mut sm_vis)) = start_marker_q.get_single_mut() {
        if gs.editor_mode {
            let wp = grid_to_world(gs.start_point.0 as f32, gs.start_point.1 as f32);
            sm_tf.translation = wp.extend(Z_DEBUG);
            *sm_vis = Visibility::Visible;
        } else {
            *sm_vis = Visibility::Hidden;
        }
    }

    // Always animate visual idle motions.
    let fc_f = fc as f32;
    for (mut spike, mut tf) in &mut spikes {
        tf.rotation = Quat::from_rotation_z(-spike.timer / 25.0);
        spike.timer += 1.0;
    }
    let bob = (fc_f / 10.0).sin();
    for (tc, mut tf) in &mut winstars {
        let wp = grid_to_world(tc.gx as f32, tc.gy as f32);
        tf.translation = Vec3::new(wp.x, wp.y - bob, Z_TILE);
    }
    for (tc, mut tf) in &mut keys_q {
        let wp = grid_to_world(tc.gx as f32, tc.gy as f32);
        tf.translation = Vec3::new(wp.x, wp.y - bob, Z_TILE);
    }
    let bomb_bob = -(((fc % 100) as f32) / 10.0 / PI).sin() * 10.0;
    for (tc, mut tf) in &mut bomb_items {
        let wp = grid_to_world(tc.gx as f32, tc.gy as f32);
        tf.translation = Vec3::new(wp.x, wp.y - TILE_SIZE * 0.125 - bomb_bob, Z_TILE);
    }
    let dash_off = (fc_f / 4.0).sin() * 4.0;
    for (dash, mut tf) in &mut dashes {
        let local_shift = Quat::from_rotation_z(dash.dir.bevy_rotation()) * Vec3::new(dash_off, 0.0, 0.0);
        tf.translation = Vec3::new(
            dash.base_pos.x + local_shift.x,
            dash.base_pos.y + local_shift.y,
            Z_TILE,
        );
    }

    // Update doors & iron doors sliding open.
    for (_tc, mut door, mut tf) in &mut doors {
        if door.unlocked && door.open_offset < TILE_SIZE {
            door.open_offset = (door.open_offset + 2.0).min(TILE_SIZE);
        }
        let slide = if door.rotated {
            Vec2::new(door.open_offset, 0.0)
        } else {
            Vec2::new(0.0, -door.open_offset)
        };
        tf.translation = (door.base_pos + slide).extend(Z_TILE);
    }

    for (tc, mut idoor, mut tf) in &mut iron_doors {
        idoor.unlocked = gs.button_pressed;
        if let Some(TileKind::IronDoor { ref mut unlocked }) = grid.get_mut(tc.gx, tc.gy).kind {
            *unlocked = gs.button_pressed;
        }
        if idoor.unlocked && idoor.open_offset < TILE_SIZE {
            idoor.open_offset = (idoor.open_offset + 1.0).min(TILE_SIZE);
        }
        let slide = if idoor.rotated {
            Vec2::new(idoor.open_offset, 0.0)
        } else {
            Vec2::new(0.0, -idoor.open_offset)
        };
        tf.translation = (idoor.base_pos + slide).extend(Z_TILE);
    }

    // Portals: animate rotation, cooldowns, and cyan particles.
    let mut portal_positions: Vec<(Entity, usize, usize, u32)> = Vec::new();
    let mut rng = rand::thread_rng();
    for (pe, tc, mut portal, mut tf) in &mut portals {
        if portal.cooldown == 0 {
            portal.timer += 1.0;
        } else {
            portal.cooldown -= 1;
        }
        let angle = -portal.timer / 100.0;
        tf.rotation = Quat::from_rotation_z(angle);
        portal_positions.push((pe, tc.gx, tc.gy, portal.cooldown));

        // Spawn 1 cyan particle per tick matching original `Particles(0, 0, color("cyan"), 25)`.
        let wp = grid_to_world(tc.gx as f32, tc.gy as f32);
        let p_angle = rng.gen_range(0.0..PI * 2.0);
        let p_speed = rng.gen_range(0.0..2.0);
        commands.spawn((
            LevelEntity,
            PortalParticle {
                vel: Vec2::new(p_angle.cos() * p_speed, p_angle.sin() * p_speed),
                life: 0,
            },
            Sprite {
                image: proc_sprites.particle_pixel.clone(),
                custom_size: Some(Vec2::splat(2.5)),
                ..default()
            },
            Transform::from_xyz(wp.x, wp.y, Z_PARTICLE),
        ));
    }
    for (inner_e, inner, mut tf) in &mut portal_inners {
        if let Ok((_, _, portal, _)) = portals.get(inner.parent_portal) {
            tf.rotation = Quat::from_rotation_z(portal.timer / 100.0);
        } else {
            commands.entity(inner_e).despawn();
        }
    }
    for (pe, mut particle, mut tf) in &mut particles {
        particle.life += 1;
        tf.translation.x += particle.vel.x;
        tf.translation.y += particle.vel.y;
        if particle.life > PORTAL_PARTICLE_LIFE {
            commands.entity(pe).despawn();
        }
    }

    // Traps toggle every 75 ticks (paused in editor mode).
    if !gs.editor_mode {
        for (tc, mut trap, mut vis) in &mut traps {
            if trap.timer >= TRAP_TOGGLE_TICKS {
                trap.on = !trap.on;
                trap.timer = 0;
                *vis = if trap.on {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if let Some(TileKind::Trap { ref mut on, .. }) = grid.get_mut(tc.gx, tc.gy).kind {
                    *on = trap.on;
                }
                play_sfx(&mut commands, &audio, assets.sfx_trap.clone());
            }
            trap.timer += 1;
        }

        // Cannons fire every 100 ticks.
        for (tc, mut cannon) in &mut cannons {
            if cannon.timer % CANNON_FIRE_RATE == 0 {
                let wp = grid_to_world(tc.gx as f32, tc.gy as f32);
                commands.spawn((
                    LevelEntity,
                    BulletEntity {
                        gx: tc.gx,
                        gy: tc.gy,
                        pos: wp,
                        dir: cannon.dir.grid_delta(),
                    },
                    Sprite {
                        image: proc_sprites.bullet_circle.clone(),
                        custom_size: Some(Vec2::splat(14.0)),
                        ..default()
                    },
                    Transform::from_xyz(wp.x, wp.y, Z_BULLET),
                ));
                play_sfx(&mut commands, &audio, assets.sfx_cannon.clone());
            }
            cannon.timer += 1;
        }
    }

    // Update bullets.
    let step_bullets = fc % BULLET_STEP_INTERVAL == 0;
    let lerp_factor = (dt / 0.1).clamp(0.0, 1.0);
    let mut portal_cd_updates: Vec<(Entity, u32)> = Vec::new();
    for (be, mut bullet, mut tf) in &mut bullets {
        let mut dead = false;
        if step_bullets {
            let old_x = bullet.gx;
            let old_y = bullet.gy;
            let nx_i = bullet.gx as i32 + bullet.dir.0;
            let ny_i = bullet.gy as i32 + bullet.dir.1;

            if grid.cells[old_x][old_y].deadly_count > 0 {
                grid.cells[old_x][old_y].deadly_count -= 1;
            }

            if let Some((nx, ny)) = in_bounds(nx_i, ny_i) {
                bullet.gx = nx;
                bullet.gy = ny;
                match grid.get(nx, ny).kind {
                    Some(k) if k.is_solid() => {
                        dead = true;
                        play_sfx(&mut commands, &audio, assets.sfx_bullet.clone());
                    }
                    Some(TileKind::Dash { dir }) => {
                        bullet.dir = dir.grid_delta();
                    }
                    Some(TileKind::Portal) => {
                        // Find this portal and paired portal.
                        if let Some((src_e, _, _, src_cd)) =
                            portal_positions.iter().find(|(_, px, py, _)| *px == nx && *py == ny)
                        {
                            if *src_cd == 0 {
                                if let Some((dst_e, dx, dy, _)) =
                                    portal_positions.iter().find(|(e, _, _, _)| e != src_e)
                                {
                                    bullet.gx = *dx;
                                    bullet.gy = *dy;
                                    bullet.pos = grid_to_world(*dx as f32, *dy as f32);
                                    portal_cd_updates.push((*src_e, PORTAL_COOLDOWN_TICKS));
                                    portal_cd_updates.push((*dst_e, PORTAL_COOLDOWN_TICKS));
                                }
                            }
                        }
                    }
                    None => {
                        grid.cells[nx][ny].deadly_count += 1;
                    }
                    _ => {}
                }
            } else {
                dead = true;
            }
        }

        if dead {
            commands.entity(be).despawn();
            continue;
        }
        let target = grid_to_world(bullet.gx as f32, bullet.gy as f32);
        bullet.pos += (target - bullet.pos) * lerp_factor;
        tf.translation = bullet.pos.extend(Z_BULLET);
    }

    // Placed bombs fuse & explosion.
    let mut destroyed_cells: Vec<(usize, usize)> = Vec::new();
    for (be, tc, mut bomb, mut sprite) in &mut bombs {
        if bomb.timer <= 0 {
            // Destroy adjacent weak stones.
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                if let Some(((ax, ay), cell)) = grid.adj(tc.gx, tc.gy, dx, dy) {
                    if matches!(cell.kind, Some(TileKind::Stone { weak: true })) {
                        destroyed_cells.push((ax, ay));
                    }
                }
            }
            destroyed_cells.push((tc.gx, tc.gy));
            commands.entity(be).despawn_recursive();
            play_sfx(&mut commands, &audio, assets.sfx_explode.clone());
            continue;
        }

        if bomb.timer <= BOMB_EXPLOSION_START_TICKS {
            if bomb.boom_frame < 10 && fc % 2 == 0 {
                bomb.boom_frame += 1;
            }
            sprite.image = assets.explosion_sheet.clone();
            sprite.texture_atlas = Some(TextureAtlas {
                layout: assets.explosion_layout.clone(),
                index: bomb.boom_frame,
            });
            sprite.custom_size = Some(Vec2::splat(TILE_SIZE));
        } else {
            let m = 2.0 - (bomb.timer as f32 / BOMB_FUSE_TICKS as f32);
            let h = TILE_SIZE + (bomb.timer as f32 * m).sin();
            sprite.custom_size = Some(Vec2::new(TILE_SIZE, h));
        }
        bomb.timer -= 1;
    }

    for (cx, cy) in destroyed_cells {
        if let Some(e) = grid.get_mut(cx, cy).entity.take() {
            commands.entity(e).despawn_recursive();
        }
        grid.get_mut(cx, cy).kind = None;
    }

    // Player simulation.
    if gs.play {
        if let Ok((mut player, mut tf, mut sprite)) = player_q.get_single_mut() {
            // Grid step every 10 ticks.
            if fc % MOVE_INTERVAL == 0 && (player.dir.0 != 0 || player.dir.1 != 0) {
                let nx = player.grid_x as i32 + player.dir.0;
                let ny = player.grid_y as i32 + player.dir.1;
                if let Some((gx, gy)) = in_bounds(nx, ny) {
                    player.grid_x = gx;
                    player.grid_y = gy;
                }
            }

            // Check `playerFront` (tile directly ahead in `player.dir`).
            if player.dir.0 != 0 || player.dir.1 != 0 {
                if let Some(((fx, fy), fcell)) = grid.adj(player.grid_x, player.grid_y, player.dir.0, player.dir.1) {
                    if let Some(TileKind::Door { unlocked: false }) = fcell.kind {
                        if player.keys > 0 {
                            player.keys -= 1;
                            if let Some(TileKind::Door { ref mut unlocked }) = grid.get_mut(fx, fy).kind {
                                *unlocked = true;
                            }
                            if let Some(fe) = grid.get(fx, fy).entity {
                                if let Ok((_, mut d, _)) = doors.get_mut(fe) {
                                    d.unlocked = true;
                                }
                            }
                            play_sfx(&mut commands, &audio, assets.sfx_door.clone());
                        }
                    }
                    if grid.get(fx, fy).is_solid() {
                        player.dir = (0, 0);
                        if gs.collide_sfx_timer.is_none() {
                            gs.collide_sfx_timer = Some(0.025);
                        }
                    }
                }
            }

            // Check `playerOn` (current cell).
            let px = player.grid_x;
            let py = player.grid_y;
            let on_kind = grid.get(px, py).kind;
            match on_kind {
                Some(TileKind::WinStar) => {
                    gs.win_anim = MAX_WIN_ANIM;
                    gs.pending_next_level = true;
                    play_sfx(&mut commands, &audio, assets.sfx_win.clone());
                }
                Some(TileKind::Key) => {
                    player.keys += 1;
                    if let Some(e) = grid.get_mut(px, py).entity.take() {
                        commands.entity(e).despawn_recursive();
                    }
                    grid.get_mut(px, py).kind = None;
                    play_sfx(&mut commands, &audio, assets.sfx_key.clone());
                }
                Some(TileKind::BombItem) => {
                    player.bombs += 1;
                    if let Some(e) = grid.get_mut(px, py).entity.take() {
                        commands.entity(e).despawn_recursive();
                    }
                    grid.get_mut(px, py).kind = None;
                }
                Some(TileKind::Button { pressed: false }) => {
                    gs.button_pressed = true;
                    if let Some(TileKind::Button { ref mut pressed }) = grid.get_mut(px, py).kind {
                        *pressed = true;
                    }
                    if let Some(be) = grid.get(px, py).entity {
                        if let Ok((_, mut btn, mut bspr)) = buttons.get_mut(be) {
                            btn.pressed = true;
                            if let Some(ref mut atlas) = bspr.texture_atlas {
                                atlas.index = 1;
                            }
                        }
                    }
                    play_sfx(&mut commands, &audio, assets.sfx_button.clone());
                }
                Some(TileKind::Dash { dir }) => {
                    let (dx, dy) = dir.grid_delta();
                    let blocked = grid.adj(px, py, dx, dy).is_some_and(|(_, c)| c.is_solid());
                    if !blocked {
                        player.dir = (dx, dy);
                    }
                }
                Some(TileKind::Spikes) => {
                    play_sfx(&mut commands, &audio, assets.sfx_die.clone());
                    gs.pending_restart = true;
                }
                Some(TileKind::Trap { on: true, .. }) => {
                    play_sfx(&mut commands, &audio, assets.sfx_die.clone());
                    gs.pending_restart = true;
                }
                Some(TileKind::Portal) => {
                    if let Some((src_e, _, _, src_cd)) =
                        portal_positions.iter().find(|(_, gx, gy, _)| *gx == px && *gy == py)
                    {
                        if *src_cd == 0 {
                            if let Some((dst_e, dx, dy, _)) =
                                portal_positions.iter().find(|(e, _, _, _)| e != src_e)
                            {
                                player.grid_x = *dx;
                                player.grid_y = *dy;
                                let wp = grid_to_world(*dx as f32, *dy as f32);
                                player.pos = wp;
                                tf.translation = wp.extend(Z_PLAYER);
                                portal_cd_updates.push((*src_e, PORTAL_COOLDOWN_TICKS));
                                portal_cd_updates.push((*dst_e, PORTAL_COOLDOWN_TICKS));
                                play_sfx(&mut commands, &audio, assets.sfx_portal.clone());
                            }
                        }
                    }
                }
                _ => {}
            }

            // Deadly cell check (bullet hit).
            if grid.get(player.grid_x, player.grid_y).is_deadly() && !gs.editor_mode {
                play_sfx(&mut commands, &audio, assets.sfx_die.clone());
                gs.pending_restart = true;
            }

            // Smooth interpolation + squash/bob animation.
            let target = grid_to_world(player.grid_x as f32, player.grid_y as f32);
            player.pos += (target - player.pos) * lerp_factor;
            tf.translation = player.pos.extend(Z_PLAYER);
            sprite.custom_size = Some(Vec2::new(TILE_SIZE, TILE_SIZE - bob));
        }
    }

    // Apply portal cooldown updates.
    for (pe, cd) in portal_cd_updates {
        if let Ok((_, _, mut portal, _)) = portals.get_mut(pe) {
            portal.cooldown = cd;
        }
    }
}
