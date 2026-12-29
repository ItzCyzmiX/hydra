# Getting started

Hydra is a component-based 2D Rust framework backed by SDL3. This guide covers
installation and how to start the included example; use the [topic guides](README.md)
for focused API details.

## Requirements

Hydra uses SDL3, SDL3_image, and SDL3_mixer. The repository includes a Nix development
shell that provides the native libraries and Rust tools:

```bash
nix develop
```

On Linux without Nix, install the SDL3 development packages for your distribution.

Windows builds use the SDL3, SDL3_image and SDL3_mixer binaries in `libs/`.
These libraries must also be available to the Windows toolchain at runtime.

## Add Hydra

Add Hydra to your project's `Cargo.toml`:

```toml
[dependencies]
hydra3 = "0.2"
```

## Run the example

From the repository root:

```bash
cargo run --example main
```

The example is a small game demonstrating the component lifecycle, shared state,
keyboard input, rectangle rendering, and collision checks.

See [lifecycle and shared state](docs/lifecycle.md) for engine setup details and
[components](docs/components.md) for the callback interface.
