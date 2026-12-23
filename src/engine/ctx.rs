use std::collections::HashSet;

use crate::{
    Engine, EngineResult,
    engine::{audio::Audio, engine::ComponentID},
    enums::{Keys, MouseButton},
};

type Command<S> = Box<dyn FnOnce(&mut Engine<S>) -> EngineResult<ComponentID>>;

pub struct Ctx<T> {
    pub(crate) commands: Vec<Command<T>>,
    pub dt: f32,
    pub(crate) keys_pressed: HashSet<u32>,
    pub(crate) button_pressed: HashSet<u8>,
    pub(crate) running: bool,
    pub(crate) mouse_pos: (f32, f32),
    pub audio: Audio,
    pub(crate) _next_id: u64,
    pub(crate) _current: ComponentID,
}

impl<T> Ctx<T> {
    pub(crate) fn new() -> EngineResult<Self> {
        Ok(Ctx {
            dt: 0.0,
            keys_pressed: HashSet::new(),
            button_pressed: HashSet::new(),
            running: true,
            mouse_pos: (0.0, 0.0),
            audio: Audio::new()?,
            commands: Vec::new(),
            _next_id: 1,
            _current: ComponentID(0),
        })
    }
    // fn reserve_id(&mut self) -> ComponentID {
    //     self.next_id += 1;
    //     ComponentID(self.next_id)
    // }

    pub fn is_key_held(&self, key: Keys) -> bool {
        self.keys_pressed.contains(&(key as u32))
    }

    pub fn is_mouse_held(&self, button: MouseButton) -> bool {
        self.button_pressed.contains(&(button.into()))
    }

    pub fn get_mouse_position(&self) -> (f32, f32) {
        self.mouse_pos
    }

    pub fn exit(&mut self) {
        self.running = false
    }

    //     pub fn spawn<C: Component<T> + 'static>(&mut self) -> ComponentID {
    //         let id = self.reserve_id();
    //         self.commands
    //             .push(Box::new(move |engine| engine.add::<C>()));
    //         id
    //     }
    //
    //     pub fn kill(&mut self, id: ComponentID) -> ComponentID {
    //         self.commands
    //             .push(Box::new(move |engine| engine.kill(id.clone())));
    //         id
    //     }
}
