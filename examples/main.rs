use hydra3::{
    Color, Component, Ctx, Engine, EngineResult, MusicPlaybackState, Renderer, Sprite,
    enums::{
        DrawMode,
        Event::{self},
        Keys, MouseButton, WindowFlags,
    },
    shapes::{Point, Rect},
};

struct GameState {}

struct Player {
    rect: Rect,
    sprite: Sprite,
    sprite2: Sprite,
    point1: Point,
    point2: Point,
}

impl Component<GameState> for Player {
    fn create(
        _state: &mut GameState,
        ctx: &mut Ctx<GameState>,
        gfx: &mut Renderer,
    ) -> EngineResult<Self> {
        ctx.audio
            .load_music("examples/sans.mp3", "sans", true, 1.0)?;

        Ok(Player {
            rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            sprite: Sprite::new(
                "examples/ultron.jpg",
                Rect::new(0.0, 0.0, 100.0, 100.0),
                None,
                gfx,
            )?,
            sprite2: Sprite::new(
                "examples/ultron.jpg",
                Rect::new(100.0, 0.0, 100.0, 100.0),
                None,
                gfx,
            )?,

            point1: Point { x: 0.0, y: 0.0 },
            point2: Point { x: 100.0, y: 100.0 },
        })
    }

    fn on(
        &mut self,
        _state: &mut GameState,
        ctx: &mut Ctx<GameState>,
        event: &Event,
    ) -> EngineResult<()> {
        match event {
            Event::KeyReleased(key) => match *key {
                Keys::SPACE => {
                    self.sprite.kill();
                    self.sprite2.kill();
                    match ctx.audio.get_music_state("sans")? {
                        MusicPlaybackState::Paused | MusicPlaybackState::Stopped => {
                            ctx.audio.play_music("sans")?
                        }
                        MusicPlaybackState::Playing => ctx.audio.pause_music("sans")?,
                    }
                }
                Keys::ESCAPE => ctx.exit(),

                Keys::DOWN => ctx
                    .audio
                    .set_music_vol("sans", ctx.audio.get_music_vol("sans")? - 0.1)?,
                _ => {}
            },

            Event::MouseMoved(x, y, _, _) => {
                self.point2.x = *x;
                self.point2.y = *y;
            }
            _ => {}
        };
        Ok(())
    }

    fn draw(&mut self, _state: &GameState, gfx: &mut Renderer) -> EngineResult<()> {
        gfx.set_draw_color(Color {
            r: 100,
            g: 100,
            b: 100,
            a: 255,
        })?;
        gfx.draw_rect(self.rect, DrawMode::Filled)?;

        gfx.draw_sprite(&mut self.sprite)?;
        gfx.draw_sprite(&mut self.sprite2)?;

        gfx.set_draw_color(Color::white())?;
        gfx.draw_line(self.point1, self.point2)?;

        Ok(())
    }

    fn update(&mut self, _state: &mut GameState, ctx: &mut Ctx<GameState>) -> EngineResult<()> {
        if ctx.is_key_held(Keys::D) {
            self.rect.x += 100.0 * ctx.dt;
            self.sprite.dest_rect.x += 10.0 * ctx.dt;
        }

        if ctx.is_mouse_held(MouseButton::Left) {
            self.sprite.dest_rect.x = ctx.get_mouse_position().0;
            self.sprite.dest_rect.y = ctx.get_mouse_position().1;
        }

        Ok(())
    }

    fn free(&mut self, _state: &mut GameState, _ctx: &mut Ctx<GameState>) -> EngineResult<()> {
        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new(GameState {})?;

    engine.create_window("Test", 640, 360, WindowFlags::RESIZABLE.into())?;
    engine.add::<Player>()?;

    engine.run()?;

    Ok(())
}
