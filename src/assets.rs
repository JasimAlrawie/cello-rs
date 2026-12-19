use bevy::prelude::*;

/// Pre-loaded handles to every sprite, atlas layout, font, and sound effect.
/// Loaded once at startup so gameplay performs zero dynamic asset lookups.
#[derive(Resource)]
pub struct GameAssets {
    pub font: Handle<Font>,

    // Single-frame images
    pub background: Handle<Image>,
    pub player: Handle<Image>,
    pub winstar: Handle<Image>,
    pub key: Handle<Image>,
    pub door: Handle<Image>,
    pub irondoor: Handle<Image>,
    pub cannon: Handle<Image>,
    pub dash: Handle<Image>,
    pub trap: Handle<Image>,
    pub bomb: Handle<Image>,
    pub crack: Handle<Image>,

    // Sprite sheets + precomputed atlas layouts
    pub tile_sheet: Handle<Image>,
    pub tile_sheet_layout: Handle<TextureAtlasLayout>,
    pub stone_indices: Vec<usize>,
    pub spikes_index: usize,

    pub button_sheet: Handle<Image>,
    pub button_layout: Handle<TextureAtlasLayout>,

    pub mutebtn_sheet: Handle<Image>,
    pub mutebtn_layout: Handle<TextureAtlasLayout>,

    pub explosion_sheet: Handle<Image>,
    pub explosion_layout: Handle<TextureAtlasLayout>,

    pub portal_sheet: Handle<Image>,
    pub portal_layout: Handle<TextureAtlasLayout>,

    // Audio
    pub music: Handle<AudioSource>,
    pub sfx_move: Handle<AudioSource>,
    pub sfx_die: Handle<AudioSource>,
    pub sfx_win: Handle<AudioSource>,
    pub sfx_collide: Handle<AudioSource>,
    pub sfx_cannon: Handle<AudioSource>,
    pub sfx_bullet: Handle<AudioSource>,
    pub sfx_button: Handle<AudioSource>,
    pub sfx_key: Handle<AudioSource>,
    pub sfx_door: Handle<AudioSource>,
    pub sfx_explode: Handle<AudioSource>,
    pub sfx_dash: Handle<AudioSource>,
    pub sfx_trap: Handle<AudioSource>,
    pub sfx_portal: Handle<AudioSource>,
}

impl FromWorld for GameAssets {
    fn from_world(world: &mut World) -> Self {
        let (tile_sheet_layout, button_layout, mutebtn_layout, explosion_layout, portal_layout) = {
            let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
            let ts = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), 16, 16, None, None));
            let btn = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), 2, 1, None, None));
            let mute = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), 2, 1, None, None));
            let exp = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), 12, 1, None, None));
            let port = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), 2, 1, None, None));
            (ts, btn, mute, exp, port)
        };

        let asset_server = world.resource::<AssetServer>();

        // Exact stone indices from original `initSheets()`:
        // (1..10, row 0) and (1..5, row 12) on a 16-column 32x32 sheet.
        let mut stone_indices = Vec::with_capacity(13);
        for col in 1..10 {
            stone_indices.push(col); // row 0
        }
        for col in 1..5 {
            stone_indices.push(12 * 16 + col); // row 12
        }
        // Spikes index from `getTile(0, 15)` on a 16-column sheet.
        let spikes_index = 15 * 16;

        Self {
            font: asset_server.load("pixboy.ttf"),

            background: asset_server.load("images/background.png"),
            player: asset_server.load("images/player.png"),
            winstar: asset_server.load("images/winstar.png"),
            key: asset_server.load("images/key.png"),
            door: asset_server.load("images/door.png"),
            irondoor: asset_server.load("images/irondoor.png"),
            cannon: asset_server.load("images/cannon.png"),
            dash: asset_server.load("images/dash.png"),
            trap: asset_server.load("images/trap.png"),
            bomb: asset_server.load("images/bomb.png"),
            crack: asset_server.load("images/crack.png"),

            tile_sheet: asset_server.load("images/tileSheet.png"),
            tile_sheet_layout,
            stone_indices,
            spikes_index,

            button_sheet: asset_server.load("images/button.png"),
            button_layout,

            mutebtn_sheet: asset_server.load("images/mutebtn.png"),
            mutebtn_layout,

            explosion_sheet: asset_server.load("images/explosion.png"),
            explosion_layout,

            portal_sheet: asset_server.load("images/portal.png"),
            portal_layout,

            music: asset_server.load("sounds/music.mp3"),
            sfx_move: asset_server.load("sounds/move.wav"),
            sfx_die: asset_server.load("sounds/die.wav"),
            sfx_win: asset_server.load("sounds/win.wav"),
            sfx_collide: asset_server.load("sounds/collide.wav"),
            sfx_cannon: asset_server.load("sounds/cannon.wav"),
            sfx_bullet: asset_server.load("sounds/bullet.wav"),
            sfx_button: asset_server.load("sounds/button.wav"),
            sfx_key: asset_server.load("sounds/key.wav"),
            sfx_door: asset_server.load("sounds/door.wav"),
            sfx_explode: asset_server.load("sounds/explode.wav"),
            sfx_dash: asset_server.load("sounds/dash.wav"),
            sfx_trap: asset_server.load("sounds/trap.wav"),
            sfx_portal: asset_server.load("sounds/portal.wav"),
        }
    }
}
