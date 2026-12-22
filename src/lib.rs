// src/lib.rs
//! Hydra
mod ffi;
mod utils;

pub mod color;
pub mod engine;
pub mod enums;
pub mod objects;

pub use crate::engine::MusicPlaybackState;
pub use color::Color;
pub use engine::{Component, Ctx, Engine, EngineResult, Renderer, Window};
pub use objects::shapes;
pub use objects::sprite::Sprite;
