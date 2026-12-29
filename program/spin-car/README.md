# spin-car

The program's `src/direct_x_math.rs` is a Rust port of the parts of
[DirectXMath](https://github.com/microsoft/DirectXMath) that it needs.

This is fully self-contained except for needing:
- Rust
- Visual Studio's C++ build tools: For the libraries that Rust on Windows links against
- Windows SDK: For its libraries and the shader compiler `dxc.exe`
- The crates in `Cargo.toml`
- `VCRUNTIME140.dll`: To run it. Windows doesn't come with this, but Visual Studio and Microsoft's
  Visual C++ Redistributable do

It's linked with the LLVM linker that comes with Rust, which `.cargo/config.toml` at the root of this
repo selects for the whole workspace, because Microsoft's can't handle long paths. Cargo only finds
that file when it runs in the root of this repo or in a folder inside of it.

Use `cargo run --release -p spin-car`. Without `--release`, it also turns on Direct3D's debug layer
and checks the car's transform every frame.

It always opens in borderless fullscreen on the primary display, with VSync off.

| Key   | Action                                                   |
| ----- | -------------------------------------------------------- |
| `S`   | Keeps the car in the middle, facing +X, or lets it move  |
| `Esc` | Quits                                                    |

Each run writes `Application.log` to a new folder in `MyLogOutput` next to the exe, or to the folder
in the environment variable `SPIN_CAR_LOG_DIRECTORY`. If it can't, it runs without a log.

## Assets

The program's `Assets/Settings.json` (the paint and the sphere's resolution) and
`Assets/SceneBackground.png` are built into it, so build it again after you change them.
