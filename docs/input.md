# Input

Hydra exposes keyboard and mouse input through `Ctx` and the `Event` enum. Use held
state for continuous actions and events for one-time actions.

## Held input

```rust
if ctx.is_key_held(Keys::SPACE) {
    // Continue an action while the key is held.
}
if ctx.is_mouse_held(MouseButton::Left) {
    // Continue an action while the button is held.
}
let (mouse_x, mouse_y) = ctx.get_mouse_position();
```

Available `Keys` include letters, digits, function keys, arrows, modifiers, and
punctuation. Unknown key values map to `Keys::UNKNOWN`.

## Events

Implement `Component::on` to react to transitions and mouse movement:

```rust
fn on(
    &mut self,
    _state: &mut GameState,
    ctx: &mut Ctx,
    event: &Event,
) -> EngineResult<()> {
    match event {
        Event::KeyPressed(Keys::SPACE) => { /* pressed once */ }
        Event::KeyReleased(Keys::ESCAPE) => ctx.exit(),
        Event::MouseMoved(x, y, dx, dy) => { /* position and relative movement */ }
        Event::MousePressed(button, clicks, x, y) => { /* button press */ }
        Event::MouseReleased(button, x, y) => { /* button release */ }
        Event::Quit => ctx.exit(),
        _ => {}
    }
    Ok(())
}
```

`Event` is non-exhaustive; include a fallback arm when matching it. Key press events
are emitted on the initial press rather than every frame that a key remains down.
Mouse positions and movement deltas are provided as floating-point coordinates.
`MouseButton` has `Left`, `Middle`, `Right`, and `Other` variants.
