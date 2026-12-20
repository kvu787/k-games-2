# Build prerequisites

None beyond Rust. Build this package with `cargo build`.

## Where does `GameInput.lib` come from?

- `build.rs` links `external\GameInput.lib`, which defines `GameInputInitialize`.
- That file is a copy of `native\lib\x64\GameInput.lib` of version 4.1.327 of the Microsoft.GameInput NuGet package, at https://www.nuget.org/packages/Microsoft.GameInput.
- Microsoft licenses it under MIT. `GameInput-LICENSE.txt` has its notice.
- To change the package's version:
  - Download the new version from nuget.org. The `.nupkg` file is a zip file.
  - Replace `external\GameInput.lib` with the new version's `native\lib\x64\GameInput.lib`.
  - Compare the new version's headers with the `.rdl` files, which were transcribed from version 4.1.327's.
  - Change the version in the `winget` command below, and everywhere else in this package.

# Runtime prerequisites

If you use this package in any runnable things like programs or tests, then you must install the
GameInput MSI by running this in PowerShell:

```powershell
winget install --exact --id "Microsoft.GameInput" --source "winget" --version "4.1.327"
```

- That command will run `GameInputRedist.msi` installer contained in the GameInput NuGet package.
- This installs the GameInput redistributables to the right location and installs the GameInput background service.

You can also install the GameInput runtime via other methods as described below.

## GameInput runtime install options

### Option 1 (recommended): Game installer

The game bundles in and runs `GameInputRedist.msi` as part of its own installer.

### Option 2: Sideload the DLL

- Since GameInput 4.0, a game can instead put the NuGet package's `GameInputRedist.dll` beside its exe, without installing anything, which Microsoft calls sideloading.
- However, a sideloaded runtime can do less than an installed one.
- This is documented at https://docs.xbox.com/build/core-features/common/input/overviews/input-agility-redistributable.

### Option 3: Manual install

#### Option 3a: Download only the MSI

Instruct the user to download and run `GameInputRedist.msi` from GameInput's GitHub repo releases page at https://github.com/microsoftconnect/GameInput/releases.

#### Option 3b: Download the NuGet package with the MSI

Download and extract the NuGet package from https://www.nuget.org/packages/Microsoft.GameInput, and then run the `GameInputRedist.msi` it contains.

#### Option 3c (what this README uses): WinGet

- Use winget to install the `Microsoft.GameInput` which runs the MSI.
- This is documented at https://docs.xbox.com/build/core-features/common/input/overviews/input-nuget.
