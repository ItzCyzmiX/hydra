# Audio

## Please Note:

Audio is still very early in the engine and will be probably reworked, so expect changes in the API.

Load and play sound effects and music through `ctx.audio`, available in component
callbacks.

## Sound effects

```rust
ctx.audio.load_sfx("assets/jump.wav", "jump")?;
ctx.audio.play_sfx("jump")?;
```

## Music

Load music with an ID, looping option, and initial volume, then play it:

```rust
ctx.audio.load_music("assets/theme.mp3", "theme", true, 0.8)?;
ctx.audio.play_music("theme")?;
```

Music can be paused, have its volume changed, and be queried:

```rust
ctx.audio.pause_music("theme")?;
ctx.audio.set_music_vol("theme", 0.5)?;
let state = ctx.audio.get_music_state("theme")?;
let volume = ctx.audio.get_music_vol("theme")?;
```

`MusicPlaybackState` is `Stopped`, `Playing`, or `Paused`. Supported file extensions
are `mp3`, `wav`, `ogg`, `flac`, and `mid`.
Operations that refer to an unknown ID return an `EngineError::AssetId`. See
[errors](docs/errors.md).
