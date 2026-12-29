# Drawing and sprites

Components draw through `Renderer`, which Hydra passes to `create` and `draw`.
Each frame the renderer is cleared to black before component `draw` callbacks.
Callbacks draw in registration order, so later components render over earlier ones.
Set a color before drawing:

```rust
gfx.set_draw_color(Color::white())?;
gfx.draw_rect(Rect::new(10.0, 10.0, 100.0, 50.0), DrawMode::Filled)?;
```

## Shapes

Hydra provides `Rect` and `Point` value types:

```rust
let rect = Rect::new(x, y, width, height);
let point = Point::new(x, y);
```

`Renderer` supports:

```rust
gfx.draw_rect(rect, DrawMode::Filled)?;
gfx.draw_rect(rect, DrawMode::Outlined)?;
gfx.draw_point(point)?;
gfx.draw_line(Point::new(0.0, 0.0), Point::new(100.0, 100.0))?;
```

`Color` uses RGBA bytes (`u8`). Convenience constructors include `red`, `green`,
`blue`, `black`, `white`, and `transparent`.

## Sprites

Create sprites with an image path, destination rectangle, optional source rectangle, and
the renderer:

```rust
let mut sprite = Sprite::new(
    "assets/player.png",
    Rect::new(100.0, 100.0, 64.0, 64.0),
    None,
    gfx,
)?;
gfx.draw_sprite(&mut sprite)?;
```

Use `Some(source_rect)` to draw only a region of the image. Textures are cached by path
while a live sprite holds them. `sprite.kill()` releases the sprite's reference and
`sprite.is_alive()` reports whether it still has a texture.
Image load failures are returned as `EngineError`; see [errors](docs/errors.md).
