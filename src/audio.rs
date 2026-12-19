use bevy::audio::{PlaybackMode, Volume};
use bevy::prelude::*;

/// Global mute toggle and background music state.
#[derive(Resource, Default)]
pub struct AudioState {
    pub muted: bool,
    pub music_started: bool,
}

/// Marker component on the looping background music entity.
#[derive(Component)]
pub struct BgMusic;

/// Helper to spawn a one-shot SFX entity that despawns itself when finished.
#[inline]
pub fn play_sfx(commands: &mut Commands, audio: &AudioState, source: Handle<AudioSource>) {
    if audio.muted {
        return;
    }
    commands.spawn((
        AudioPlayer::new(source),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            volume: Volume::new(1.0),
            ..default()
        },
    ));
}

/// Starts looping background music once (e.g. when entering gameplay from start menu).
pub fn ensure_music_started(
    commands: &mut Commands,
    audio: &mut AudioState,
    music: Handle<AudioSource>,
) {
    if audio.music_started {
        return;
    }
    audio.music_started = true;
    commands.spawn((
        BgMusic,
        AudioPlayer::new(music),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            volume: Volume::new(1.0),
            paused: audio.muted,
            ..default()
        },
    ));
}

/// Applies mute state changes to the active music sink.
pub fn sync_music_mute(
    audio: Res<AudioState>,
    music_query: Query<&AudioSink, With<BgMusic>>,
) {
    if !audio.is_changed() {
        return;
    }
    for sink in &music_query {
        if audio.muted {
            sink.pause();
        } else {
            sink.play();
        }
    }
}
