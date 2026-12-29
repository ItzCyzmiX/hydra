# Lifecycle and shared state

An `Engine<S>` owns the application state, window, renderer, context, and registered
components. The normal setup order is:

1. Create the engine and provide its state.
2. Create a window.
3. Register components.
4. Run the engine loop.

```rust
let mut engine = Engine::new(GameState::new())?;
engine.create_window("My game", 640, 360, WindowFlags::RESIZABLE.into())?;
engine.add::<Player>()?;
engine.run()?;
```

Create the window before registering components or calling `run`.

## Frame loop

While running, Hydra handles pending events, calls each component's `update`, clears
the renderer, calls each component's `draw`, and presents the frame. Components are
updated and drawn in registration order.
The loop ends after a quit event or when a component calls `ctx.exit()`. `Engine::run`
blocks until the loop ends.

## Shared state

`Engine::new` accepts one application state value. Hydra passes it to component
callbacks:

- `&mut S` in `create`, `on`, and `update`
- `&S` in `draw`
  The state is also publicly available as `engine.state`.

## Context

The `Ctx` passed to callbacks provides:

| Member                  | Purpose                                                   |
| ----------------------- | --------------------------------------------------------- |
| `dt`                    | Time in seconds since the previous frame, capped at `0.1` |
| `audio`                 | Audio loading and playback                                |
| `is_key_held(key)`      | Whether a key is currently held                           |
| `is_mouse_held(button)` | Whether a mouse button is currently held                  |
| `get_mouse_position()`  | Latest mouse coordinates as an `(x, y)` pair              |
| `exit()`                | Request that the engine loop stop                         |

See [input](docs/input.md), [audio](docs/audio.md), and [components](docs/components.md) for callback-specific usage.
