# Components

Components implement `Component<S>` to respond to events, update shared application
state, and draw. The `S` type is the state type passed to `Engine::new`.

```rust
impl Component<GameState> for Player {
    fn create(
        _state: &mut GameState,
        _ctx: &mut Ctx,
        _gfx: &mut Renderer,
    ) -> EngineResult<Self> {
        Ok(Self)
    }
    fn update(&mut self, state: &mut GameState, ctx: &mut Ctx) -> EngineResult<()> {
        if ctx.is_key_held(Keys::A) {
            state.player_x -= 180.0 * ctx.dt;
        }
        Ok(())
    }
    fn draw(&mut self, state: &GameState, gfx: &mut Renderer) -> EngineResult<()> {
        gfx.set_draw_color(Color::blue())?;
        gfx.draw_rect(
            Rect::new(state.player_x, state.player_y, 32.0, 32.0),
            DrawMode::Filled,
        )
    }
}
```

## Callbacks

| Method   | When it runs                                  |
| -------- | --------------------------------------------- |
| `create` | Once when the component is added              |
| `on`     | For each supported input or quit event        |
| `update` | Once per frame, before drawing                |
| `draw`   | Once per frame, after the renderer is cleared |
| `free`   | When the engine is dropped                    |
|          |

Only `create` is required. The other callbacks default to no-ops.

Each callback returns
`EngineResult`, so errors can be propagated with `?`.

The renderer is passed to `create` and `draw`. `on` and `update` receive state and
context, but not the renderer.

## Registration and removal

Add a component after creating the window:

```rust
let id: ComponentID = engine.add::<Player>()?;
```

`Engine::kill(id)` removes the component at that ID. It does not call the component's
`free` callback; `free` is called for components still registered when the engine is
dropped. Because IDs are the components' current vector positions, removing one shifts
the positions of later components. Avoid reusing IDs after removal.
See [lifecycle and shared state](docs/lifecycle.md) for frame ordering and shared state,
and [input](docs/input.md) for event handling.
