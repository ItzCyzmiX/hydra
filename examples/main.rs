use hydra3::{
    Color, Component, Ctx, Engine, EngineResult, Renderer,
    enums::{
        DrawMode,
        Event::{self},
        Keys, WindowFlags,
    },
    shapes::Rect,
};

const WORLD_WIDTH: f32 = 640.0;
const WORLD_HEIGHT: f32 = 360.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GamePhase {
    Playing,
    GameOver,
}

struct Enemy {
    rect: Rect,
    speed: f32,
    alive: bool,
}

struct Bullet {
    rect: Rect,
    speed: f32,
    alive: bool,
}

struct GameState {
    phase: GamePhase,
    player_rect: Rect,
    enemies: Vec<Enemy>,
    bullets: Vec<Bullet>,
    enemy_spawn_timer: f32,
    shoot_cooldown: f32,
    score: u32,
}

impl GameState {
    fn new() -> Self {
        Self {
            phase: GamePhase::Playing,
            player_rect: Rect::new(40.0, WORLD_HEIGHT * 0.5 - 20.0, 40.0, 40.0),
            enemies: Vec::new(),
            bullets: Vec::new(),
            enemy_spawn_timer: 0.75,
            shoot_cooldown: 0.0,
            score: 0,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn spawn_bullet(&mut self) {
        let b = Rect::new(
            self.player_rect.x + self.player_rect.w,
            self.player_rect.y + self.player_rect.h * 0.5 - 4.0,
            16.0,
            8.0,
        );
        self.bullets.push(Bullet {
            rect: b,
            speed: 460.0,
            alive: true,
        });
    }

    fn spawn_enemy(&mut self) {
        // Deterministic-feeling variation without pulling in `rand`.
        let slot = (self
            .score
            .wrapping_mul(37)
            .wrapping_add(self.enemies.len() as u32 * 73))
            % 7;
        let y = 24.0 + slot as f32 * 44.0;
        self.enemies.push(Enemy {
            rect: Rect::new(WORLD_WIDTH, y, 32.0, 32.0),
            speed: 140.0 + (self.score.min(20) as f32) * 5.0,
            alive: true,
        });
    }

    fn update_world(&mut self, dt: f32) {
        if self.phase != GamePhase::Playing {
            return;
        }

        self.shoot_cooldown = (self.shoot_cooldown - dt).max(0.0);

        // 1. Spawn enemies on a timer
        self.enemy_spawn_timer -= dt;
        if self.enemy_spawn_timer <= 0.0 {
            self.spawn_enemy();
            self.enemy_spawn_timer = 0.85;
        }

        // 2. Move bullets & cull offscreen
        for bullet in &mut self.bullets {
            bullet.rect.x += bullet.speed * dt;
            if bullet.rect.x > WORLD_WIDTH {
                bullet.alive = false;
            }
        }

        // 3. Move enemies & check player collision / offscreen despawn
        for enemy in &mut self.enemies {
            enemy.rect.x -= enemy.speed * dt;

            if rects_overlap(enemy.rect, self.player_rect) {
                enemy.alive = false;
                self.phase = GamePhase::GameOver;
            } else if enemy.rect.x + enemy.rect.w < 0.0 {
                enemy.alive = false;
            }
        }

        // 4. Bullet vs. enemy collisions (mark both dead; sweep after)
        for bullet in &mut self.bullets {
            if !bullet.alive {
                continue;
            }
            for enemy in &mut self.enemies {
                if !enemy.alive {
                    continue;
                }
                if rects_overlap(bullet.rect, enemy.rect) {
                    bullet.alive = false;
                    enemy.alive = false;
                    self.score += 1;
                    break;
                }
            }
        }

        // 5. Despawn pass
        self.bullets.retain(|b| b.alive);
        self.enemies.retain(|e| e.alive);
    }
}

fn rects_overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

struct Player;

impl Component<GameState> for Player {
    fn create(_state: &mut GameState, _ctx: &mut Ctx, _gfx: &mut Renderer) -> EngineResult<Self> {
        Ok(Player)
    }

    fn on(&mut self, state: &mut GameState, ctx: &mut Ctx, event: &Event) -> EngineResult<()> {
        if let Event::KeyReleased(key) = event {
            match *key {
                Keys::ESCAPE => ctx.exit(),
                Keys::R if state.phase == GamePhase::GameOver => state.reset(),
                _ => {}
            }
        }
        Ok(())
    }

    fn update(&mut self, state: &mut GameState, ctx: &mut Ctx) -> EngineResult<()> {
        if state.phase != GamePhase::Playing {
            return Ok(());
        }

        let speed = 240.0;
        let r = &mut state.player_rect;

        if ctx.is_key_held(Keys::A) {
            r.x -= speed * ctx.dt;
        }
        if ctx.is_key_held(Keys::D) {
            r.x += speed * ctx.dt;
        }
        if ctx.is_key_held(Keys::W) {
            r.y -= speed * ctx.dt;
        }
        if ctx.is_key_held(Keys::S) {
            r.y += speed * ctx.dt;
        }

        r.x = r.x.clamp(0.0, WORLD_WIDTH - r.w);
        r.y = r.y.clamp(0.0, WORLD_HEIGHT - r.h);

        if ctx.is_key_held(Keys::SPACE) && state.shoot_cooldown <= 0.0 {
            state.spawn_bullet();
            state.shoot_cooldown = 0.2;
        }

        Ok(())
    }

    fn draw(&mut self, state: &GameState, gfx: &mut Renderer) -> EngineResult<()> {
        let color = match state.phase {
            GamePhase::Playing => Color {
                r: 90,
                g: 180,
                b: 255,
                a: 255,
            },
            GamePhase::GameOver => Color {
                r: 140,
                g: 140,
                b: 140,
                a: 255,
            },
        };
        gfx.set_draw_color(color)?;
        gfx.draw_rect(state.player_rect, DrawMode::Filled)?;
        Ok(())
    }
}

struct WorldSystem;

impl Component<GameState> for WorldSystem {
    fn create(_state: &mut GameState, _ctx: &mut Ctx, _gfx: &mut Renderer) -> EngineResult<Self> {
        Ok(WorldSystem)
    }

    fn update(&mut self, state: &mut GameState, ctx: &mut Ctx) -> EngineResult<()> {
        state.update_world(ctx.dt);
        Ok(())
    }

    fn draw(&mut self, state: &GameState, gfx: &mut Renderer) -> EngineResult<()> {
        gfx.set_draw_color(Color {
            r: 255,
            g: 230,
            b: 90,
            a: 255,
        })?;
        for bullet in &state.bullets {
            gfx.draw_rect(bullet.rect, DrawMode::Filled)?;
        }

        gfx.set_draw_color(Color {
            r: 235,
            g: 80,
            b: 80,
            a: 255,
        })?;
        for enemy in &state.enemies {
            gfx.draw_rect(enemy.rect, DrawMode::Filled)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new(GameState::new())?;

    engine.create_window(
        "Test",
        WORLD_WIDTH as u32,
        WORLD_HEIGHT as u32,
        WindowFlags::RESIZABLE.into(),
    )?;
    engine.add::<WorldSystem>()?;
    engine.add::<Player>()?;

    engine.run()?;
    Ok(())
}
