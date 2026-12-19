use crate::assets::GameAssets;
use crate::audio::{ensure_music_started, AudioState};
use crate::constants::*;
use crate::game::{AppState, GameState, PlayerEntity};
use bevy::prelude::*;

/// Marker for UI entities belonging to specific states.
#[derive(Component)]
pub struct MenuUiRoot;

#[derive(Component)]
pub struct LevelSelectorUiRoot;

#[derive(Component)]
pub struct CreditsUiRoot;

#[derive(Component)]
pub struct HudUiRoot;

#[derive(Component)]
pub struct EndScreenUiRoot;

#[derive(Component)]
pub struct EditorUiRoot;

/// Persistent UI markers.
#[derive(Component)]
pub struct MuteButton;

#[derive(Component)]
pub struct HudLevelText;

#[derive(Component)]
pub struct HudKeysText;

#[derive(Component)]
pub struct HudBombsText;

#[derive(Component)]
pub struct FloatingTitle;

#[derive(Component)]
pub struct ToastNode;

#[derive(Component)]
pub struct ToastText;

#[derive(Component)]
pub struct WinCurtain;

#[derive(Component)]
pub struct WinCurtainText;

#[derive(Component)]
pub struct EndPlayerImage;

#[derive(Component)]
pub enum MenuAction {
    Start,
    Levels,
    Credits,
    CloseCredits,
    SelectLevel(usize),
    ToggleMute,
    EditorTool(&'static str),
    EditorSetStart,
}

#[derive(Component)]
pub struct EditorToolBtn(&'static str);

/// Persistent top-right mute button & bottom-left watermark (matches `index.html` + `style.css`).
pub fn setup_persistent_ui(mut commands: Commands, assets: Res<GameAssets>) {
    // Mute button (top-right).
    commands.spawn((
        MuteButton,
        Button,
        MenuAction::ToggleMute,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(8.0),
            top: Val::Px(8.0),
            width: Val::Px(48.0),
            height: Val::Px(48.0),
            ..default()
        },
        ImageNode::from_atlas_image(
            assets.mutebtn_sheet.clone(),
            TextureAtlas {
                layout: assets.mutebtn_layout.clone(),
                index: 0,
            },
        ),
        ZIndex(100),
    ));

    // Copyright / version watermark (bottom-left).
    commands.spawn((
        Text::new("@jasimdev\n2.0v"),
        TextFont {
            font: assets.font.clone(),
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            bottom: Val::Px(8.0),
            ..default()
        },
        ZIndex(90),
    ));

    // Win transition curtain (sweeps up from bottom).
    commands
        .spawn((
            WinCurtain,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Percent(100.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            Visibility::Hidden,
            ZIndex(80),
        ))
        .with_children(|parent| {
            parent.spawn((
                WinCurtainText,
                Text::new("Level 1"),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 40.0,
                    ..default()
                },
                TextColor(COLOR_ACCENT),
            ));
        });

    // Toast message box (exact match to CSS `.msg`).
    commands
        .spawn((
            ToastNode,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                padding: UiRect::all(Val::Px(12.0)),
                margin: UiRect {
                    left: Val::Px(-220.0),
                    ..default()
                },
                max_width: Val::Px(440.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.92)),
            Visibility::Hidden,
            ZIndex(85),
        ))
        .with_children(|parent| {
            parent.spawn((
                ToastText,
                Text::new(""),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 26.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });
}

fn spawn_teal_button(
    parent: &mut ChildBuilder,
    font: &Handle<Font>,
    label: &str,
    action: MenuAction,
    width: Val,
    height: Val,
    font_size: f32,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width,
                height,
                margin: UiRect::all(Val::Px(8.0)),
                border: UiRect {
                    top: Val::Px(2.0),
                    left: Val::Px(2.0),
                    right: Val::Px(2.0),
                    bottom: Val::Px(8.0),
                },
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COLOR_MAIN),
            BorderColor(COLOR_ACCENT),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size,
                    ..default()
                },
                TextColor(COLOR_ACCENT),
            ));
        });
}

pub fn spawn_start_menu(mut commands: Commands, assets: Res<GameAssets>) {
    commands
        .spawn((
            MenuUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            ZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((
                FloatingTitle,
                Text::new("CELLO"),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 132.0,
                    ..default()
                },
                TextColor(COLOR_ACCENT),
                Node {
                    margin: UiRect::bottom(Val::Px(24.0)),
                    ..default()
                },
            ));

            spawn_teal_button(
                root,
                &assets.font,
                "START",
                MenuAction::Start,
                Val::Px(260.0),
                Val::Px(72.0),
                32.0,
            );
            spawn_teal_button(
                root,
                &assets.font,
                "LEVELS",
                MenuAction::Levels,
                Val::Px(260.0),
                Val::Px(72.0),
                32.0,
            );
            spawn_teal_button(
                root,
                &assets.font,
                "CREDITS",
                MenuAction::Credits,
                Val::Px(260.0),
                Val::Px(72.0),
                32.0,
            );
        });
}

pub fn despawn_start_menu(mut commands: Commands, q: Query<Entity, With<MenuUiRoot>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}

pub fn spawn_level_selector(mut commands: Commands, assets: Res<GameAssets>) {
    commands
        .spawn((
            LevelSelectorUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(COLOR_CREAM_BG),
            ZIndex(60),
        ))
        .with_children(|root| {
            // Teal header bar.
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(COLOR_MAIN),
            ))
            .with_children(|hdr| {
                hdr.spawn((
                    Text::new("Select Level"),
                    TextFont {
                        font: assets.font.clone(),
                        font_size: 36.0,
                        ..default()
                    },
                    TextColor(COLOR_ACCENT),
                ));
            });

            // Grid of 50 level buttons (10 cols x 5 rows).
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                padding: UiRect::all(Val::Px(16.0)),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_content: AlignContent::Center,
                ..default()
            })
            .with_children(|panel| {
                for lvl in 1..=LEVEL_COUNT {
                    spawn_teal_button(
                        panel,
                        &assets.font,
                        &lvl.to_string(),
                        MenuAction::SelectLevel(lvl),
                        Val::Px(72.0),
                        Val::Px(72.0),
                        28.0,
                    );
                }
            });
        });
}

pub fn despawn_level_selector(mut commands: Commands, q: Query<Entity, With<LevelSelectorUiRoot>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}

pub fn spawn_credits(mut commands: Commands, assets: Res<GameAssets>) {
    let entries = [
        ("Karar - @3twi26", "motivation and level 49 creator"),
        ("Shaas - @sha_s0.5", "cannon idea + inspiration"),
        ("Saad - @kamisato.saad", "motivation + color picker"),
        ("Laith - @dr.alraiw", "bug buster + portal idea"),
        ("Qahar - @qahar.alrawi", "game tester + ideas getter"),
        ("Mustafa - @lov.ek", "bug reporter + motivation"),
        ("and finally me @jasimdev", "made the game"),
    ];

    commands
        .spawn((
            CreditsUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            ZIndex(60),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(64.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(COLOR_MAIN),
            ))
            .with_children(|hdr| {
                hdr.spawn((
                    Button,
                    MenuAction::CloseCredits,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.0),
                        top: Val::Px(10.0),
                        width: Val::Px(44.0),
                        height: Val::Px(44.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("X"),
                        TextFont {
                            font: assets.font.clone(),
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(COLOR_ACCENT),
                    ));
                });

                hdr.spawn((
                    Text::new("Thanks for everybody who supported me"),
                    TextFont {
                        font: assets.font.clone(),
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(COLOR_ACCENT),
                ));
            });

            root.spawn(Node {
                width: Val::Percent(75.0),
                margin: UiRect::top(Val::Px(32.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                ..default()
            })
            .with_children(|list| {
                for (name, role) in entries {
                    list.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(name),
                            TextFont {
                                font: assets.font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        row.spawn((
                            Text::new(role),
                            TextFont {
                                font: assets.font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(COLOR_ACCENT),
                        ));
                    });
                }
            });
        });
}

pub fn despawn_credits(mut commands: Commands, q: Query<Entity, With<CreditsUiRoot>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}

pub fn spawn_hud(mut commands: Commands, assets: Res<GameAssets>) {
    commands
        .spawn((
            HudUiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                top: Val::Px(12.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            ZIndex(20),
        ))
        .with_children(|hud| {
            hud.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(24.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    HudKeysText,
                    Text::new(""),
                    TextFont {
                        font: assets.font.clone(),
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(COLOR_ACCENT),
                ));
                row.spawn((
                    HudBombsText,
                    Text::new(""),
                    TextFont {
                        font: assets.font.clone(),
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(COLOR_ACCENT),
                ));
            });

            hud.spawn((
                HudLevelText,
                Text::new("level: 1"),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(COLOR_ACCENT),
            ));
        });

    // Built-in editor sidebar (hidden until `/` is pressed).
    let tools = [
        "stone",
        "win-star",
        "spikes",
        "key",
        "door",
        "button",
        "iron-door",
        "cannon",
        "dash",
        "trap",
        "bomb-item",
        "portal",
    ];
    commands
        .spawn((
            EditorUiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(136.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(4.0)),
                row_gap: Val::Px(4.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.13, 0.13, 0.2, 0.92)),
            Visibility::Hidden,
            ZIndex(70),
        ))
        .with_children(|ed| {
            ed.spawn((
                Text::new("Editor (/)"),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            ed.spawn((
                Button,
                MenuAction::EditorSetStart,
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(6.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.25, 0.35)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Start Point"),
                    TextFont {
                        font: assets.font.clone(),
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });

            for t in tools {
                ed.spawn((
                    Button,
                    EditorToolBtn(t),
                    MenuAction::EditorTool(t),
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(5.0)),
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.08, 0.08, 0.15)),
                    BorderColor(Color::srgb(0.35, 0.35, 0.45)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(t),
                        TextFont {
                            font: assets.font.clone(),
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            }
        });
}

pub fn despawn_hud(
    mut commands: Commands,
    hud_q: Query<Entity, With<HudUiRoot>>,
    ed_q: Query<Entity, With<EditorUiRoot>>,
) {
    for e in &hud_q {
        commands.entity(e).despawn_recursive();
    }
    for e in &ed_q {
        commands.entity(e).despawn_recursive();
    }
}

pub fn spawn_end_screen(mut commands: Commands, assets: Res<GameAssets>) {
    commands
        .spawn((
            EndScreenUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(32.0),
                ..default()
            },
            BackgroundColor(Color::BLACK),
            ZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("The End"),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 64.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            root.spawn((
                EndPlayerImage,
                Node {
                    width: Val::Px(TILE_SIZE * 2.0),
                    height: Val::Px(TILE_SIZE * 2.0),
                    ..default()
                },
                ImageNode::new(assets.player.clone()),
            ));
            spawn_teal_button(
                root,
                &assets.font,
                "LEVELS",
                MenuAction::Levels,
                Val::Px(220.0),
                Val::Px(60.0),
                26.0,
            );
        });
}

pub fn despawn_end_screen(mut commands: Commands, q: Query<Entity, With<EndScreenUiRoot>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}

/// Unified button click handler across menu, level selector, credits, mute, and editor.
pub fn handle_ui_buttons(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut audio: ResMut<AudioState>,
    mut gs: ResMut<GameState>,
    mut next_state: ResMut<NextState<AppState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut interactions: Query<(&Interaction, &MenuAction, Option<&mut BorderColor>), (Changed<Interaction>, With<Button>)>,
    mut mute_img: Query<&mut ImageNode, With<MuteButton>>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        audio.muted = !audio.muted;
        for mut img in &mut mute_img {
            if let Some(ref mut atlas) = img.texture_atlas {
                atlas.index = usize::from(audio.muted);
            }
        }
    }

    for (interaction, action, border) in &mut interactions {
        match interaction {
            Interaction::Hovered => {
                if let Some(mut b) = border {
                    *b = BorderColor(Color::WHITE);
                }
            }
            Interaction::None => {
                if let Some(mut b) = border {
                    *b = BorderColor(COLOR_ACCENT);
                }
            }
            Interaction::Pressed => {
                if let Some(mut b) = border {
                    *b = BorderColor(COLOR_ACCENT);
                }
                match *action {
                    MenuAction::Start => {
                        ensure_music_started(&mut commands, &mut audio, assets.music.clone());
                        gs.pending_load = Some(1);
                        next_state.set(AppState::Playing);
                    }
                    MenuAction::Levels => {
                        next_state.set(AppState::LevelSelector);
                    }
                    MenuAction::Credits => {
                        next_state.set(AppState::Credits);
                    }
                    MenuAction::CloseCredits => {
                        next_state.set(AppState::StartMenu);
                    }
                    MenuAction::SelectLevel(lvl) => {
                        ensure_music_started(&mut commands, &mut audio, assets.music.clone());
                        gs.pending_load = Some(lvl);
                        next_state.set(AppState::Playing);
                    }
                    MenuAction::ToggleMute => {
                        audio.muted = !audio.muted;
                        for mut img in &mut mute_img {
                            if let Some(ref mut atlas) = img.texture_atlas {
                                atlas.index = usize::from(audio.muted);
                            }
                        }
                    }
                    MenuAction::EditorTool(tool) => {
                        gs.editor_tool = tool;
                        gs.start_point_set = false;
                    }
                    MenuAction::EditorSetStart => {
                        gs.start_point_set = !gs.start_point_set;
                    }
                }
            }
        }
    }
}

/// Updates HUD counters, floating menu title, toast notification, win curtain, and editor visibility.
pub fn update_ui(
    time: Res<Time>,
    gs: Res<GameState>,
    player_q: Query<&PlayerEntity>,
    mut title_q: Query<&mut Node, (With<FloatingTitle>, Without<ToastNode>, Without<WinCurtain>, Without<EndPlayerImage>)>,
    mut end_img_q: Query<&mut Node, (With<EndPlayerImage>, Without<FloatingTitle>, Without<ToastNode>, Without<WinCurtain>)>,
    mut lvl_text_q: Query<&mut Text, (With<HudLevelText>, Without<HudKeysText>, Without<HudBombsText>, Without<ToastText>, Without<WinCurtainText>)>,
    mut keys_text_q: Query<&mut Text, (With<HudKeysText>, Without<HudLevelText>, Without<HudBombsText>, Without<ToastText>, Without<WinCurtainText>)>,
    mut bombs_text_q: Query<&mut Text, (With<HudBombsText>, Without<HudLevelText>, Without<HudKeysText>, Without<ToastText>, Without<WinCurtainText>)>,
    mut toast_node_q: Query<(&mut Node, &mut Visibility, &mut BackgroundColor), (With<ToastNode>, Without<FloatingTitle>, Without<WinCurtain>, Without<EndPlayerImage>)>,
    mut toast_text_q: Query<(&mut Text, &mut TextColor), (With<ToastText>, Without<HudLevelText>, Without<HudKeysText>, Without<HudBombsText>, Without<WinCurtainText>)>,
    mut curtain_q: Query<(&mut Node, &mut Visibility), (With<WinCurtain>, Without<ToastNode>, Without<FloatingTitle>, Without<EndPlayerImage>)>,
    mut curtain_text_q: Query<&mut Text, (With<WinCurtainText>, Without<HudLevelText>, Without<HudKeysText>, Without<HudBombsText>, Without<ToastText>)>,
    mut editor_q: Query<&mut Visibility, (With<EditorUiRoot>, Without<ToastNode>, Without<WinCurtain>)>,
    mut tool_btns: Query<(&EditorToolBtn, &mut BackgroundColor), Without<ToastNode>>,
) {
    let t = time.elapsed_secs();

    for mut node in &mut title_q {
        node.top = Val::Px((t * 3.0).sin() * 8.0);
    }
    for mut node in &mut end_img_q {
        node.top = Val::Px((gs.frame_count as f32 / 10.0).sin() * 4.0);
    }

    if gs.is_changed() {
        for mut txt in &mut lvl_text_q {
            txt.0 = format!("level: {}", gs.level);
        }
    }
    if let Ok(player) = player_q.get_single() {
        for mut txt in &mut keys_text_q {
            let expected_len = if player.keys > 0 { 6 } else { 0 };
            if expected_len == 0 && !txt.0.is_empty() {
                txt.0.clear();
            } else if player.keys > 0 {
                let s = format!("Keys: {}", player.keys);
                if txt.0 != s {
                    txt.0 = s;
                }
            }
        }
        for mut txt in &mut bombs_text_q {
            if player.bombs == 0 && !txt.0.is_empty() {
                txt.0.clear();
            } else if player.bombs > 0 {
                let s = format!("Bombs: {}", player.bombs);
                if txt.0 != s {
                    txt.0 = s;
                }
            }
        }
    }

    // Toast notification animation.
    for (mut node, mut vis, mut bg) in &mut toast_node_q {
        if let Some(ref toast) = gs.toast {
            if toast.elapsed < TOAST_DELAY_SECS {
                *vis = Visibility::Hidden;
            } else {
                *vis = Visibility::Visible;
                let active_t = toast.elapsed - TOAST_DELAY_SECS;
                let (alpha, top_pct) = if active_t <= TOAST_HOLD_SECS {
                    (1.0, 50.0)
                } else {
                    let f = ((active_t - TOAST_HOLD_SECS) / TOAST_FADE_SECS).clamp(0.0, 1.0);
                    (1.0 - f, 50.0 - f * 30.0)
                };
                node.top = Val::Percent(top_pct);
                *bg = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9 * alpha));
                for (mut tt, mut tc) in &mut toast_text_q {
                    tt.0 = toast.text.clone();
                    tc.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
                }
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Win transition curtain.
    for (mut node, mut vis) in &mut curtain_q {
        if gs.win_anim > 0 {
            *vis = Visibility::Visible;
            let pct = (1.0 - gs.win_anim as f32 / MAX_WIN_ANIM as f32) * 100.0;
            node.top = Val::Percent(pct);
            for mut ct in &mut curtain_text_q {
                ct.0 = format!("Level {}", gs.level);
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }

    for mut vis in &mut editor_q {
        *vis = if gs.editor_mode {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (btn, mut bg) in &mut tool_btns {
        *bg = if btn.0 == gs.editor_tool {
            BackgroundColor(COLOR_MAIN)
        } else {
            BackgroundColor(Color::srgb(0.08, 0.08, 0.15))
        };
    }
}
