# Build prerequisites

- Install the .NET SDK, 10 or later, which provides the `dotnet` command.
  - Visual Studio installs it with its ".NET desktop development" workload.
  - Or get it from https://dotnet.microsoft.com/download.
- Then build this package with `cargo build`.

## How the build gets the GameInput NuGet package

- `build.rs` uses `dotnet` to restore the Microsoft.GameInput NuGet package, and links its `native\lib\x64\GameInput.lib`.
- NuGet puts the package in its global packages folder, which by default is `%UserProfile%\.nuget\packages`.

| Path                    | Contents                                                     |
| ----------------------- | ------------------------------------------------------------ |
| `NuGetPackages.csproj`  | The NuGet packages that `build.rs` restores                  |
| `packages.lock.json`    | Pins the packages' content by its hash                       |
| `Directory.Build.props` | Puts `dotnet`'s restore output in the repo's `target` folder |
| `../../nuget.config`    | Restores from nuget.org only                                 |
| `../../global.json`     | The .NET SDK versions that the restore accepts               |

- `build.rs` restores in locked mode, so the build fails if `NuGetPackages.csproj` and `packages.lock.json` disagree.
- To change the package's version:
  - Change it in `NuGetPackages.csproj`.
  - Run `dotnet restore library\gameinput-bindings\NuGetPackages.csproj --force-evaluate` to update `packages.lock.json`.
  - Change the version in the `winget` command below to match it.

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
