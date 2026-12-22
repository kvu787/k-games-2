# rust-spinning-car-test

A car that moves and spins past a sphere, on [library/gui-2](library/gui-2/README.md).

## Scene

A car moves back and forth along X while it turns, past a sphere and a red cube, on green ground,
seen by an orthographic camera. The car and the sphere are painted with
[SimplePaint](library/simple-paint/README.md), and the ground and the cube are each one unlit
color. A card of text floats at the bottom left, out of the car's path.

## Run

```powershell
cargo run --release -- --display <id>
```

Or double-click `HumanRun.cmd`, which opens it on the primary display.
Given an identifier that isn't connected, it prints the ones that are.

| Key  | Action                                                  |
| ---- | ------------------------------------------------------- |
| `F2` | Shows or hides the card                                 |
| `S`  | Keeps the car in the middle, facing +X, or lets it move |

## Settings

`Settings.json` has the settings that every program has, and:

| Setting                    | Value                                                                                                                   |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `SimplePaintShader_<Part>` | The material of a part of the car, or of the sphere, in [PaintSettings](library/paint-settings/README.md)' format       |
| `Sphere`                   | `UResolution`, from 4 to 512 vertices around each ring, and `VResolution`, from 2 to 512 bands from pole to pole        |

To tune a material, paint it in MeshModeler, a program in the k-games-1 repo, save the model, and
copy the paint from its `Models/<name>.json`.

## Testing

```powershell
cargo test
```

The scripts in `tests/scripts` give the real program its input, on a fixed clock, and check what it
does, as [library/gui-2](library/gui-2/README.md#testing) describes. This runs one without taking
focus, and saves what it captures in the output folder:

```powershell
cargo run --release -- --display <id> --no-activate --no-input --script tests\scripts\Keys.json --output target\ScriptOutput\Keys
```

## Where this comes from

This is a self-contained copy of `Program/spinning-car-test-2` in the k-games-1 repo, at commit
7a16700e, with its tests, and in `library`, every library that it uses. What the libraries' READMEs
and comments say is in `Program` or `Test` is only in that repo.
