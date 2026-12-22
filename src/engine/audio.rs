use std::{collections::HashMap, ffi::CString, hash::Hash};

use crate::{
    ffi::{
        sdl,
        sdl_mixer::{
            MIX_Audio, MIX_CreateMixerDevice, MIX_CreateTrack, MIX_Init, MIX_LoadAudio,
            MIX_PlayAudio, MIX_PlayTrack, MIX_SetTrackAudio, MIX_Track, SDL_Mixer,
        },
    },
    utils::sdl_error,
};

pub struct Sfx {
    audio: *mut MIX_Audio,
}

pub struct Music {
    audio: *mut MIX_Audio,
    pub looping: bool,
}

pub struct Audio {
    pub(crate) mixer: *mut SDL_Mixer,
    pub(crate) sfxs: HashMap<String, Sfx>,
    pub(crate) music: HashMap<String, Music>,
}

impl Audio {
    pub(crate) fn new() -> Result<Audio, String> {
        unsafe {
            if !MIX_Init() {
                return Err(sdl_error());
            }

            // 0xFFFFFFFF is the default audio device
            let mixer = MIX_CreateMixerDevice(0xFFFFFFFF, core::mem::zeroed());

            if mixer.is_null() {
                return Err(sdl_error());
            }

            Ok(Audio {
                mixer,
                sfxs: HashMap::new(),
                music: HashMap::new(),
            })
        }
    }

    //     pub fn createTrack(&mut self, id: &str) -> Result<(), String> {
    //         unsafe {
    //             let track = MIX_CreateTrack(self.mixer);
    //
    //             if track.is_null() {
    //                 return Err(sdl_error());
    //             }
    //
    //             self.tracks.insert(
    //                 id.to_string(),
    //                 Track {
    //                     current_audio: core::mem::zeroed(),
    //                     mix_track: track,
    //                 },
    //             );
    //
    //             Ok(())
    //         }
    //     }
    //
    pub fn load_music(&mut self, path: &str, id: &str, looping: bool) -> Result<(), String> {
        unsafe {
            let c_str = CString::new(path).map_err(|e| e.to_string())?;
            let audio = MIX_LoadAudio(self.mixer, c_str.as_ptr(), false);

            if audio.is_null() {
                return Err(sdl_error());
            }
            self.sfxs.insert(id.into(), Sfx { audio });
            Ok(())
        }
    }

    pub fn load_sfx(&mut self, path: &str, id: &str) -> Result<(), String> {
        unsafe {
            let c_str = CString::new(path).map_err(|e| e.to_string())?;
            let audio = MIX_LoadAudio(self.mixer, c_str.as_ptr(), false);

            if audio.is_null() {
                return Err(sdl_error());
            }
            self.sfxs.insert(id.into(), Sfx { audio });
            Ok(())
        }
    }

    pub fn play_sfx(&self, id: &str) -> Result<(), String> {
        unsafe {
            let audio = self.sfxs.get(id).expect("This sfx id doesnt exit");

            if !MIX_PlayAudio(self.mixer, audio.audio) {
                return Err(sdl_error());
            }
        }
        Ok(())
    }
}
