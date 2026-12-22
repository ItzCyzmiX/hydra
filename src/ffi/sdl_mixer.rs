use core::ffi::c_char;
use core::marker::{PhantomData, PhantomPinned};
use std::ffi::c_uint;

#[repr(C)]
#[allow(non_snake_case)]
pub struct SDL_AudioSpec {
    SDL_AUDIO_FORMAT: c_uint,
    channels: i32,
    freq: i32,
}

#[repr(C)]
pub struct SDL_Mixer {
    _private: [u8; 0],
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

#[repr(C)]
pub struct MIX_Track {
    _private: [u8; 0],
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

#[repr(C)]
pub struct MIX_Audio {
    _private: [u8; 0],
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

#[link(name = "SDL3_mixer")]
unsafe extern "C" {
    pub fn MIX_Init() -> bool;

    pub fn MIX_Quit();

    pub fn MIX_CreateMixerDevice(devid: u64, spec: *const SDL_AudioSpec) -> *mut SDL_Mixer;

    pub fn MIX_DestroyMixer(mixer: *mut SDL_Mixer);

    pub fn MIX_CreateTrack(mixer: *mut SDL_Mixer) -> *mut MIX_Track;

    pub fn MIX_DestroyTrack(track: *mut MIX_Track);

    pub fn MIX_LoadAudio(
        mixer: *mut SDL_Mixer,
        path: *const c_char,
        precoded: bool,
    ) -> *mut MIX_Audio;

    pub fn MIX_DestroyAudio(audio: *mut MIX_Audio);

    pub fn MIX_SetTrackAudio(track: *mut MIX_Track, audio: *mut MIX_Audio) -> bool;

    pub fn MIX_PlayTrack(track: *mut MIX_Track, options: u64) -> bool;

    pub fn MIX_TrackPlaying(track: *mut MIX_Track) -> bool;

    pub fn MIX_PauseTrack(track: *mut MIX_Track) -> bool;

    pub fn MIX_TrackPaused(track: *mut MIX_Track) -> bool;

    pub fn MIX_SetTrackGain(track: *mut MIX_Track, gain: f32) -> bool;

    pub fn MIX_GetTrackGain(track: *mut MIX_Track) -> f32;

    pub fn MIX_PlayAudio(mixer: *mut SDL_Mixer, audio: *mut MIX_Audio) -> bool;
}
