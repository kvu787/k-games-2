# Build prerequisites

You can build this package by simply running `cargo build`.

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

T game bundles in and runs `GameInputRedist.msi` as part of its own installer.

### Option 2: Sideload DLL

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
