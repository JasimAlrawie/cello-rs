mod assets;
mod audio;
mod constants;
mod game;
mod level;
mod ui;

use assets::GameAssets;
use audio::{sync_music_mute, AudioState};
use constants::{FIXED_HZ, WORLD_H, WORLD_W};
use game::{
    handle_editor_mouse, handle_input, orient_adjacent_tiles,
    process_level_requests, setup_world, smooth_render_transforms, tick_player, tick_portals_and_hazards, tick_timers_and_idle, AppState, CellGrid, GameState, ProceduralSprites,
};
use level::LevelBank;
use ui::{
    despawn_credits, despawn_end_screen, despawn_hud, despawn_level_selector, despawn_start_menu,
    handle_ui_buttons, setup_persistent_ui, spawn_credits, spawn_end_screen, spawn_hud,
    spawn_level_selector, spawn_start_menu, update_ui,
};

use bevy::prelude::*;
use bevy::window::PresentMode;

fn main() {
    let level_bank = LevelBank::load_all();

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Cello".into(),
                        resolution: (WORLD_W, WORLD_H).into(),
                        present_mode: PresentMode::AutoVsync,
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                })
                // Crisp nearest-neighbor scaling matching p5.js `noSmooth()`.
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .insert_resource(level_bank)
        .init_resource::<GameAssets>()
        .init_resource::<ProceduralSprites>()
        .init_resource::<AudioState>()
        .init_resource::<GameState>()
        .init_resource::<CellGrid>()
        .init_state::<AppState>()
        .add_systems(Startup, (setup_world, setup_persistent_ui))
        // State-scoped UI lifecycle
        .add_systems(OnEnter(AppState::StartMenu), spawn_start_menu)
        .add_systems(OnExit(AppState::StartMenu), despawn_start_menu)
        .add_systems(OnEnter(AppState::LevelSelector), spawn_level_selector)
        .add_systems(OnExit(AppState::LevelSelector), despawn_level_selector)
        .add_systems(OnEnter(AppState::Credits), spawn_credits)
        .add_systems(OnExit(AppState::Credits), despawn_credits)
        .add_systems(OnEnter(AppState::Playing), spawn_hud)
        .add_systems(OnExit(AppState::Playing), despawn_hud)
        .add_systems(OnEnter(AppState::EndScreen), spawn_end_screen)
        .add_systems(OnExit(AppState::EndScreen), despawn_end_screen)
        // Global UI & audio systems
        .add_systems(Update, (handle_ui_buttons, update_ui, sync_music_mute))
        // Gameplay systems (active only during Playing)
        .add_systems(
            Update,
            (
                handle_input,
                handle_editor_mouse,
                process_level_requests,
                orient_adjacent_tiles,
                smooth_render_transforms,
            )
                .chain()
                .run_if(in_state(AppState::Playing)),
        )
        .add_systems(
            FixedUpdate,
            (tick_timers_and_idle, tick_portals_and_hazards, tick_player).chain().run_if(in_state(AppState::Playing)),
        )
        .run();
}
