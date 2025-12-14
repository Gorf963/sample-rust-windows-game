# sample-rust-windows-game

A sample Windows game written in Rust using the `winit` and `wgpu` crates.

## Features

- Window creation and management using `winit`
- Event handling for keyboard and mouse input
- Hardware-accelerated graphics rendering using `wgpu`
- Interactive background color that changes with mouse movement
- Exit the game with ESC key or by closing the window

## Requirements

- Rust 1.70 or later
- A graphics card with Vulkan, DirectX 12, Metal, or OpenGL ES 3.0+ support

## Building

To build the project, run:

```bash
cargo build --release
```

## Running

To run the game, execute:

```bash
cargo run --release
```

Or run the compiled binary from:

```bash
./target/release/sample-rust-windows-game
```

## Controls

- **ESC**: Exit the game
- **Mouse Movement**: Changes the background color based on cursor position
- **Close Button**: Exit the game

## Dependencies

- `winit` - Cross-platform window creation and event loop
- `wgpu` - Modern, safe, portable graphics API
- `pollster` - Async runtime for blocking on futures
- `env_logger` - Simple logger for debugging
- `log` - Logging facade

## License

This project is provided as a sample for educational purposes.
