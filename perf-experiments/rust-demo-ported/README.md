# rust-demo-ported

A Rust port of [cpp-demo](../cpp-demo), to compare how fast they run. A car moves back and forth
past a sphere while it turns, in front of a background image.

The program is in `program/rust-demo-ported`.

Its matrices come from DirectXMath, so that they're exactly the same as cpp-demo's. DirectXMath is
only C++ headers, so the program's `src/matrix.cpp` makes the functions that it uses callable from
Rust.

It needs nothing outside of this folder except Rust, LLVM (for the C++ compiler, `clang-cl.exe`,
which must be on PATH), Visual Studio's C++ build tools (for their headers and libraries), the
Windows SDK (for DirectXMath and the shader compiler, `dxc.exe`), and the crates in `Cargo.toml`.

It's linked with the LLVM linker that comes with Rust, which `.cargo/config.toml` selects, because
Microsoft's can't handle long paths. Cargo only finds that file when it runs in this folder or in
one inside of it, which the scripts below take care of.

## Build and run

```powershell
.\Build.cmd
.\Run.cmd
```

These use release builds. For a debug build, which also turns on Direct3D's debug layer and checks
the car's transform every frame, add `-Configuration Debug` to both.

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

Its `src/car_mesh.rs` and the background image come from cpp-demo, which has the Blender model and
the script that makes them.

## Windows API bindings

`library/windows-bindings-raw` only has what this program uses. To bind more, add names to
`program/generate-windows-bindings/src/main.rs`, and run:

```powershell
cargo run -p generate-windows-bindings
```
