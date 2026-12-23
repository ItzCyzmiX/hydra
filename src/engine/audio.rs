use crate::{
    EngineResult,
    engine::engine::EngineError,
    ffi::{
        sdl::{SDL_CreateProperties, SDL_DestroyProperties, SDL_SetNumberProperty},
        sdl_mixer::{
            MIX_Audio, MIX_CreateMixerDevice, MIX_CreateTrack, MIX_DestroyAudio, MIX_DestroyTrack,
            MIX_GetTrackGain, MIX_Init, MIX_LoadAudio, MIX_PauseTrack, MIX_PlayAudio,
            MIX_PlayTrack, MIX_SetTrackAudio, MIX_SetTrackGain, MIX_Track, MIX_TrackPaused,
            MIX_TrackPlaying, SDL_Mixer,
        },
    },
    utils::{sdl_error, validate_asset},
};
use std::{collections::HashMap, ffi::CString};

pub struct Sfx {
    audio: *mut MIX_Audio,
}

pub struct Music {
    track: *mut MIX_Track,
    audio: *mut MIX_Audio,
    pub looping: bool,
}

pub struct Audio {
    pub(crate) mixer: *mut SDL_Mixer,
    pub(crate) sfxs: HashMap<String, Sfx>,
    pub(crate) music: HashMap<String, Music>,
    suported_file_types: &'static [&'static str; 5],
}

impl Drop for Audio {
    fn drop(&mut self) {
        unsafe {
            for sfx in self.sfxs.values() {
                MIX_DestroyAudio(sfx.audio);
            }
            for music in self.music.values() {
                MIX_DestroyAudio(music.audio);
                MIX_DestroyTrack(music.track);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicPlaybackState {
    Stopped,
    Playing,
    Paused,
}

impl Audio {
    pub(crate) fn new() -> EngineResult<Audio> {
        unsafe {
            if !MIX_Init() {
                return Err(EngineError::Sdl {
                    call: "MIX_Init",
                    message: sdl_error(),
                });
            }

            // 0xFFFFFFFF is the default audio device
            let mixer = MIX_CreateMixerDevice(0xFFFFFFFF, core::mem::zeroed());

            if mixer.is_null() {
                return Err(EngineError::Sdl {
                    call: "MIX_CreateMixerDevice",
                    message: sdl_error(),
                });
            }

            Ok(Audio {
                mixer,
                sfxs: HashMap::new(),
                music: HashMap::new(),
                suported_file_types: &["mp3", "wav", "ogg", "flac", "mid"],
            })
        }
    }

    pub fn load_music(
        &mut self,
        path: &str,
        id: &str,
        looping: bool,
        volume: f32,
    ) -> EngineResult<()> {
        unsafe {
            validate_asset(path, self.suported_file_types.into())?;

            let c_str = CString::new(path).expect(&format!("Couldn't load {path}"));
            let audio = MIX_LoadAudio(self.mixer, c_str.as_ptr(), false);
            if audio.is_null() {
                return Err(EngineError::Sdl {
                    call: "MIX_LoadAudio",
                    message: sdl_error(),
                });
            }

            let track = MIX_CreateTrack(self.mixer);
            if track.is_null() {
                return Err(EngineError::Sdl {
                    call: "MIX_CreateTrack",
                    message: sdl_error(),
                });
            }

            if !MIX_SetTrackAudio(track, audio) {
                return Err(EngineError::Sdl {
                    call: "MIX_SetTrackAudio",
                    message: sdl_error(),
                });
            }

            if !MIX_SetTrackGain(track, volume) {
                return Err(EngineError::Sdl {
                    call: "MIX_SetTrackGain",
                    message: sdl_error(),
                });
            }

            self.music.insert(
                id.into(),
                Music {
                    track,
                    audio: core::mem::zeroed(),
                    looping,
                },
            );
        }
        Ok(())
    }

    pub fn play_music(&self, id: &str) -> EngineResult<()> {
        unsafe {
            let music = self.music.get(id).ok_or(EngineError::AssetId {
                kind: "Music".into(),
                id: id.into(),
            })?;
            let options = SDL_CreateProperties();

            if !SDL_SetNumberProperty(
                options,
                c"SDL_mixer.play.loops".as_ptr(),
                if music.looping { -1 } else { 0 },
            ) {
                return Err(EngineError::Sdl {
                    call: "SDL_SetNumberProperty",
                    message: sdl_error(),
                });
            }

            if !MIX_PlayTrack(music.track, options) {
                return Err(EngineError::Sdl {
                    call: "MIX_PlayTrack",
                    message: sdl_error(),
                });
            }

            SDL_DestroyProperties(options);
        }
        Ok(())
    }

    pub fn pause_music(&self, id: &str) -> EngineResult<()> {
        let music = self.music.get(id).ok_or(EngineError::AssetId {
            kind: "Music".into(),
            id: id.into(),
        })?;
        unsafe {
            if !MIX_PauseTrack(music.track) {
                return Err(EngineError::Sdl {
                    call: "MIX_PauseTrack",
                    message: sdl_error(),
                });
            }
        }
        Ok(())
    }

    pub fn get_music_state(&self, id: &str) -> EngineResult<MusicPlaybackState> {
        let music = self.music.get(id).ok_or(EngineError::AssetId {
            kind: "Music".into(),
            id: id.into(),
        })?;
        unsafe {
            if MIX_TrackPlaying(music.track) {
                return Ok(MusicPlaybackState::Playing);
            }

            if MIX_TrackPaused(music.track) {
                return Ok(MusicPlaybackState::Paused);
            } else {
                return Ok(MusicPlaybackState::Stopped);
            }
        }
    }

    pub fn set_music_vol(&self, id: &str, volume: f32) -> EngineResult<()> {
        let music = self.music.get(id).ok_or(EngineError::AssetId {
            kind: "Music".into(),
            id: id.into(),
        })?;
        unsafe {
            if !MIX_SetTrackGain(music.track, volume.max(0.0)) {
                return Err(EngineError::Sdl {
                    call: "MIX_SetTrackGain",
                    message: sdl_error(),
                });
            };
        }
        Ok(())
    }

    pub fn get_music_vol(&self, id: &str) -> EngineResult<f32> {
        let music = self.music.get(id).ok_or(EngineError::AssetId {
            kind: "Music".into(),
            id: id.into(),
        })?;
        unsafe {
            return Ok(MIX_GetTrackGain(music.track));
        }
    }

    pub fn load_sfx(&mut self, path: &str, id: &str) -> EngineResult<()> {
        unsafe {
            validate_asset(path, self.suported_file_types.into())?;

            let c_str = CString::new(path).expect(&format!("Couldn't load sfx {path}"));
            let audio = MIX_LoadAudio(self.mixer, c_str.as_ptr(), false);

            if audio.is_null() {
                return Err(EngineError::Sdl {
                    call: "MIX_LoadAudio",
                    message: sdl_error(),
                });
            }
            self.sfxs.insert(id.into(), Sfx { audio });
        }
        Ok(())
    }

    pub fn play_sfx(&self, id: &str) -> EngineResult<()> {
        unsafe {
            let audio = self.sfxs.get(id).ok_or(EngineError::AssetId {
                kind: "Sfx".into(),
                id: id.into(),
            })?;

            if !MIX_PlayAudio(self.mixer, audio.audio) {
                return Err(EngineError::Sdl {
                    call: "MIX_PlayAudio",
                    message: sdl_error(),
                });
            }
        }
        Ok(())
    }
}
