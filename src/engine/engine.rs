use crate::engine::component::Component;
use crate::engine::ctx::Ctx;
use crate::enums::{Event, Keys};
use crate::ffi::sdl::{
    SDL_CreateRenderer, SDL_CreateWindow, SDL_DestroyWindow, SDL_EVENT_KEY_DOWN, SDL_EVENT_KEY_UP,
    SDL_EVENT_MOUSE_BUTTON_DOWN, SDL_EVENT_MOUSE_BUTTON_UP, SDL_EVENT_MOUSE_MOTION, SDL_EVENT_QUIT,
    SDL_Event, SDL_GetTicksNS, SDL_Init, SDL_PollEvent, SDL_Quit, SDL_RenderClear,
    SDL_RenderPresent, SDL_SetRenderDrawColor,
};

use crate::engine::{renderer::Renderer, window::Window};
use crate::ffi::sdl_mixer::{MIX_DestroyMixer, MIX_Quit};
use crate::objects::sprite::SpriteManager;
use crate::utils::sdl_error;
use std::collections::HashMap;
use std::ffi::CString;

pub type EngineResult<T> = Result<T, EngineError>;

pub struct Engine<T> {
    renderer: Option<Renderer>,
    window: Option<Window>,
    components: Vec<Box<dyn Component<T>>>,
    pub state: T,
    pub ctx: Ctx<T>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct ComponentID(pub u64);

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EngineError {
    #[error("no window: Call create_window before adding components or running")]
    NoWindow,

    #[error("SDL call {call} failed: {message}")]
    Sdl { call: &'static str, message: String },

    #[error("failed to load {path}, {message}")]
    AssetLoad { path: String, message: String },

    #[error("a {kind} with the id {id} does not exist")]
    AssetId { kind: String, id: String },

    #[error("no component with this id exists")]
    InvalidComponentId { id: ComponentID },
    #[error(transparent)]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl<T> Engine<T> {
    pub fn add<C: Component<T> + 'static>(&mut self) -> EngineResult<ComponentID> {
        let Some(gfx) = self.renderer.as_mut() else {
            return Err(EngineError::NoWindow);
        };
        let component = C::create(&mut self.state, &mut self.ctx, gfx)?;
        self.components.push(Box::new(component));
        Ok(ComponentID((self.components.len() - 1) as u64))
    }

    //     pub fn kill(&mut self, id: ComponentID) -> EngineResult<ComponentID> {
    //         if id.0 >= self.components.len() as u64 {
    //             return Err(EngineError::InvalidComponentId { id: id });
    //         }
    //         self.components.remove(id.0 as usize);
    //
    //         Ok(id)
    //     }
}

impl<T> Drop for Engine<T> {
    fn drop(&mut self) {
        while self.components.len() > 0 {
            self.components
                .pop()
                .unwrap()
                .free(&mut self.state, &mut self.ctx)
                .expect("Couldnt kill component");
        }

        self.renderer.take();
        self.window.take();
        unsafe {
            MIX_DestroyMixer(self.ctx.audio.mixer);
            MIX_Quit();
            SDL_Quit();
        }
    }
}

impl<T> Engine<T> {
    pub fn new(state: T) -> EngineResult<Engine<T>> {
        unsafe {
            if !SDL_Init(0x20 | 0x400 | 0x10) {
                return Err(EngineError::Sdl {
                    call: "SDL_Init",
                    message: sdl_error(),
                });
            }
        };

        Ok(Engine {
            components: Vec::new(),
            state: state,
            window: None,
            renderer: None,
            ctx: Ctx::new()?,
        })
    }

    pub fn create_window(
        &mut self,
        title: &str,
        width: u32,
        height: u32,
        flags: u64,
    ) -> EngineResult<()> {
        let title_c = CString::new(title).unwrap();

        unsafe {
            let sdl_window =
                SDL_CreateWindow(title_c.as_ptr(), width as i32, height as i32, flags as u64);
            if sdl_window.is_null() {
                return Err(EngineError::Sdl {
                    call: "SDL_CreateWindow",
                    message: sdl_error(),
                });
            }

            let sdl_renderer = SDL_CreateRenderer(sdl_window, std::ptr::null());
            if sdl_renderer.is_null() {
                SDL_DestroyWindow(sdl_window);
                return Err(EngineError::Sdl {
                    call: "SDL_CreateRenderer",
                    message: sdl_error(),
                });
            }

            self.window = Some(Window {
                sdl_window,
                title: title.to_string(),
                width: width as i32,
                height: height as i32,
            });
            self.renderer = Some(Renderer {
                sdl_renderer,
                sprite_manager: SpriteManager {
                    textures: HashMap::new(),
                },
            });
        }
        Ok(())
    }

    fn signal_event_to_components(&mut self, event: Event) -> EngineResult<()> {
        for comp in self.components.iter_mut() {
            comp.on(&mut self.state, &mut self.ctx, &event)?;
        }

        Ok(())
    }

    pub fn run(&mut self) -> EngineResult<()> {
        unsafe {
            let Some(sdl_renderer) = self.renderer.as_ref().map(|r| r.sdl_renderer) else {
                return Err(EngineError::Sdl {
                    call: "SDL_CreateRenderer",
                    message: sdl_error(),
                });
            };
            if sdl_renderer.is_null() {
                return Err(EngineError::Sdl {
                    call: "SDL_CreateRenderer",
                    message: sdl_error(),
                });
            }

            let Some(sdl_window) = self.window.as_ref().map(|r| r.sdl_window) else {
                return Err(EngineError::Sdl {
                    call: "SDL_CreateWindow",
                    message: sdl_error(),
                });
            };
            if sdl_window.is_null() {
                return Err(EngineError::NoWindow);
            }

            let mut last_time = SDL_GetTicksNS();

            while self.ctx.running {
                let now = SDL_GetTicksNS();
                self.ctx.dt = (((now - last_time) as f64 / 1_000_000_000.0) as f32).min(0.1);
                last_time = now;

                let mut event: SDL_Event = core::mem::zeroed();
                while SDL_PollEvent(&mut event) {
                    match event.r#type {
                        SDL_EVENT_QUIT => {
                            self.signal_event_to_components(Event::Quit)?;
                            self.ctx.running = false;
                            break;
                        }

                        SDL_EVENT_KEY_DOWN => {
                            if !self.ctx.keys_pressed.contains(&event.key.key) {
                                self.signal_event_to_components(Event::KeyPressed(Keys::from(
                                    event.key.key,
                                )))?;
                            }
                            self.ctx.keys_pressed.insert(event.key.key);
                        }

                        SDL_EVENT_KEY_UP => {
                            self.signal_event_to_components(Event::KeyReleased(Keys::from(
                                event.key.key,
                            )))?;
                            self.ctx.keys_pressed.remove(&event.key.key);
                        }

                        SDL_EVENT_MOUSE_MOTION => {
                            self.ctx.mouse_pos = (event.motion.x, event.motion.y);
                            self.signal_event_to_components(Event::MouseMoved(
                                event.motion.x,
                                event.motion.y,
                                event.motion.xrel,
                                event.motion.yrel,
                            ))?;
                        }

                        SDL_EVENT_MOUSE_BUTTON_DOWN => {
                            self.ctx.button_pressed.insert(event.button.button);

                            self.signal_event_to_components(Event::MousePressed(
                                event.button.button.into(),
                                event.button.clicks,
                                event.button.x,
                                event.button.y,
                            ))?;
                        }

                        SDL_EVENT_MOUSE_BUTTON_UP => {
                            self.ctx.button_pressed.remove(&event.button.button);

                            self.signal_event_to_components(Event::MouseReleased(
                                event.button.button.into(),
                                event.button.x,
                                event.button.y,
                            ))?;
                        }

                        _ => {}
                    }
                }

                if !self.ctx.running {
                    break;
                }

                for component in self.components.iter_mut() {
                    component.update(&mut self.state, &mut self.ctx)?;
                }

                for command in std::mem::take(&mut self.ctx.commands) {
                    command(self)?;
                }

                if !SDL_SetRenderDrawColor(sdl_renderer, 0, 0, 0, 255) {
                    return Err(EngineError::Sdl {
                        call: "SDL_SetRenderDrawColor",
                        message: sdl_error(),
                    });
                }
                if !SDL_RenderClear(sdl_renderer) {
                    return Err(EngineError::Sdl {
                        call: "SDL_RenderClear",
                        message: sdl_error(),
                    });
                }
                for component in self.components.iter_mut() {
                    component.draw(&mut self.state, &mut self.renderer.as_mut().unwrap())?;
                }

                if !SDL_RenderPresent(sdl_renderer) {
                    return Err(EngineError::Sdl {
                        call: "SDL_RenderPresent",
                        message: sdl_error(),
                    });
                }
            }
        }
        Ok(())
    }
}
