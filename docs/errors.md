# Errors

Engine setup, component callbacks, rendering, sprite operations, and audio operations
return `EngineResult<T>`, an alias for `Result<T, EngineError>`. Propagate failures with
`?`, or handle them explicitly:

```rust
fn main() -> EngineResult<()> {
    let mut engine = Engine::new(GameState::new())?;
    // Set up and run the engine.
    Ok(())
}
```

`EngineError` is non-exhaustive and includes:

| Variant              | Meaning                                                           |
| -------------------- | ----------------------------------------------------------------- |
| `NoWindow`           | An operation requiring a window was attempted before window setup |
| `Sdl`                | An SDL call failed; includes the call name and SDL error message  |
| `AssetLoad`          | An asset could not be loaded                                      |
| `AssetId`            | A requested audio asset ID does not exist                         |
| `InvalidComponentId` | A component ID does not exist                                     |
| `Other`              | A wrapped error from another source                               |

The enum is non-exhaustive, so matches should include a fallback arm.
