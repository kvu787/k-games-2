# rust-spinning-car-test-ported

A Rust port of [cpp-spinning-car-test](../cpp-spinning-car-test), to compare how fast they run. A
car moves back and forth past a sphere while it turns, in front of a background image.

It needs nothing outside of this folder except Rust, Visual Studio's C++ build tools (for the
linker), the Windows SDK (for its shader compiler, `dxc.exe`), and the crates in `Cargo.toml`.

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
environment variable `RUST_SPINNING_CAR_TEST_PORTED_LOG_DIRECTORY`.

## Assets

`Assets/Settings.json` (the paint and the sphere's resolution) and `Assets/SceneBackground.png` are
built into the program, so build it again after you change them.

`src/car_mesh.rs` and the background image come from cpp-spinning-car-test, which has the Blender
model and the script that makes them.

## Windows API bindings

`library/windows-bindings-raw` only has what this program uses. To bind more, add names to
`program/generate-windows-bindings/src/main.rs`, and run:

```powershell
cargo run -p generate-windows-bindings
```
