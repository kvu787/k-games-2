# rust-demo

The program is in `program/rust-demo`.

The program's `src/direct_x_math.rs` is a Rust port of the parts of
[DirectXMath](https://github.com/microsoft/DirectXMath) that it needs.

This is fully self-contained except for needing:
- Rust
- Visual Studio's C++ build tools: For the libraries that Rust on Windows links against
- Windows SDK: For its libraries and the shader compiler `dxc.exe`
- The crates in `Cargo.toml`

It's linked with the LLVM linker that comes with Rust, which `.cargo/config.toml` selects, because
Microsoft's can't handle long paths. Cargo only finds that file when it runs in this folder or in
one inside of it, which the scripts below take care of.

## Build and run

```powershell
.\Build.ps1
.\Run.ps1
```

These use release builds. For a debug build, which also turns on Direct3D's debug layer and checks
the car's transform every frame, add `-Configuration Debug` to both.

To run them from File Explorer instead, double-click `Build.cmd` and `Run.cmd`.

It always opens in borderless fullscreen on the primary display, with VSync off.

| Key   | Action                                                   |
| ----- | -------------------------------------------------------- |
| `S`   | Keeps the car in the middle, facing +X, or lets it move  |
| `Esc` | Quits                                                    |

Each run writes `Application.log` to a new folder in `MyLogOutput`, or to the folder in the
environment variable `RUST_DEMO_PORTED_LOG_DIRECTORY`.

## Assets

The program's `Assets/Settings.json` (the paint and the sphere's resolution) and
`Assets/SceneBackground.png` are built into it, so build it again after you change them.

## Windows API bindings

`library/windows-bindings-raw` only has what this program uses. To bind more, add names to
`program/generate-windows-bindings/src/main.rs`, and run:

```powershell
cargo run -p generate-windows-bindings
```
