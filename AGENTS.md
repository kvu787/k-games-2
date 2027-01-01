# For agents only

## Ignore

You must ignore everything under `documentation\human`.

## Git

- Never modify any Git remotes.
- When merging into main, always use `--no-ff`.
- Commits:
  - Avoid difficult-to-review "mega-commits".
  - When it makes sense, split work into multiple commits to make it easier to review.
  - Optimize commits for human review and understanding.
  - After you make changes, commit them. There's no need to ask the user for permission to commit.
- Branches and worktrees:
  - Run `git lfs checkout` after creating a new worktree.
  - I often use the feature in agent desktop apps in which each new session uses a new branch and worktree.
    - However, a problem I've observed is that sometimes agents reuse old branches or worktree.
    - Another problem is that sometimes agents create a worktree but not a new branch and instead use Git's weird "detached" thing.
    - So, when creating a new worktree for a new session, you must:
      - Never reuse an old branch+worktree.
      - Always create a proper branch.
      - Create a name that is human readable and uses a UUID, and use that exact name for both the worktree folder and the branch.

## Programs that open windows

Agents have frozen the Windows taskbar twice by opening several Blender windows on the user's desktop. So when you test something:

- If it works without a window, don't open one. For example, run Blender with `--background`.
- If it needs a window, open it on a hidden desktop with `Invoke-OnHiddenDesktop` from `tool\HiddenDesktop\HiddenDesktop.psm1`. It works for most programs, but these can still open a window on the user's desktop:
  - Programs that only allow one instance, such as VS Code or a browser, if the user already has one open. Start them with their own profile folder or an option for a new instance. If there's no such option, ask first.
  - Programs that start a console program in a new console. Windows can open a terminal for it. Most programs with a window always do that, and others do it for example with `Start-Process`. Blender is fine.
- Only have one window open at a time.
- Don't use the hidden desktop from hundreds of PowerShells, for example in a loop. Each one makes the user's screen a bit slower until they sign out. One PowerShell can start as many programs as it wants.
- If it has to be on the user's own desktop, ask first. Afterwards, compare the taskbar's clock with the real time. A frozen taskbar still counts as responding, so the clock is the only reliable sign.

This is how to run a program on the hidden desktop:

```powershell
Import-Module .\tool\HiddenDesktop\HiddenDesktop.psm1
Invoke-OnHiddenDesktop -FilePath $program -ArgumentList 'first', 'second' -Seconds 10
```

- If the program ends in that time, this returns its exit code. Otherwise, it saves a picture of the largest window, returns the titles of all windows, and ends the program.
- Look at the picture. If there's more than one window, a smaller one can be an error message that the program waits for.
- Pictures of programs that use OpenGL are empty. Blender does that by default, so start it with `--gpu-backend vulkan`. If you need to see what it draws with OpenGL, let it save the picture itself with `bpy.ops.screen.screenshot`.
- To press keys or to run several programs at once, use `Start-OnHiddenDesktop`. `Get-Help Start-OnHiddenDesktop -Full` explains it, and says what's different there. Its programs end together with the PowerShell that started them, so do everything with them in the same command.

Any window that you open on the user's own desktop, for whatever reason, must be on the left-most monitor that isn't the primary one. This finds it:

```powershell
Add-Type -AssemblyName System.Windows.Forms
[Windows.Forms.Screen]::AllScreens | Where-Object { -not $_.Primary } | Sort-Object { $_.Bounds.X } | Select-Object -First 1
```

- Look it up every time, because the monitors can change.
- Make the window open there, instead of moving it there afterwards.
- If there's no such monitor, or the program can't open there, don't open it. Tell the user why and ask what to do.

# For agents and humans

## Where to find certain things on this machine

- Various programs: `%UserProfile%\Program\`
- Various external repositories: `%UserProfile%\RepositoryExternal\`

## Rust

Do not use rustfmt.

Exception: windows-bindgen automatically runs rustfmt on code it generates. This is fine.

## Blender

When working with Blender stuff, you may refer to these local copies of Blender repos:

- `%UserProfile%\RepositoryExternal\blender`
- `%UserProfile%\RepositoryExternal\blender-manual`

## Stuff this machine should have

- Blender
  - Download the portable ZIP from https://www.blender.org/download/lts/
  - Extract into `%UserProfile\program`
- DirectX Math
  - https://github.com/microsoft/DirectXMath
  - Clone into `%UserProfile\RepositoryExternal`
- LLVM
  - Download and install the Windows x64 MSI from https://github.com/llvm/llvm-project/releases
  - Not all releases have an MSI for Windows x64, so use the latest one that does
  - After running the MSI, ensure these are added to PATH:
    - C:\Program Files\LLVM\bin
    - %UserProfile%\AppData\Local\Python\pythoncore-3.15-64
- Microsoft GameInput
  - Download from https://www.nuget.org/packages/Microsoft.GameInput
  - Extract into `%UserProfile\program`
- Microsoft PIX
  - Download and install the MSI from https://devblogs.microsoft.com/pix/download/
- Microsoft Sysinternals
  - Download SysinternalsSuite.zip from https://learn.microsoft.com/en-us/sysinternals/downloads/
  - Extract into `%UserProfile\program`
- Nvidia FrameView
  - Download and install from https://www.nvidia.com/en-us/geforce/technologies/frameview/
- Nvidia Streamline
  - Download ZIP from https://github.com/NVIDIA-RTX/Streamline/releases
  - Extract into `%UserProfile\program`
- PowerShell 7 or newer
- PresentMon CLI
  - Download the x64 EXE from https://github.com/GameTechDev/PresentMon/releases
  - Copy into `%UserProfile\program`
  - Also download and install the MSI to get the GUI app
- PresentMon GUI
  - Download and install the x64 MSI from https://github.com/GameTechDev/PresentMon/releases
- Python
- Visual Studio 2026
  - Workloads:
    - .NET desktop development
    - Desktop development with C++
    - WinUI application development
    - Game development with C++

You may use or refer to any of these.

## Style

- For single and double quotes, only use the ASCII forms: `'`, `"`
- Never use these: `“`, `”`, `‘`, `’`, etc.

## OS shell

- Use PowerShell.
- Avoid Command Prompt.
  - Exception 1: Use Command Prompt when strictly necessary.
  - Exception 2: Use Command Prompt `*.cmd` files when creating a convenient way for users to run something by simply double-clicking a `*.cmd` file from File Explorer.
    - Even in this case, the `*.cmd` file should, when possible, simply wrap a PowerShell script file or otherwise minimize the amount of logic in the `*.cmd` file.
- Unless strictly necessary, avoid other shells such as Bash, Zsh, sh, etc.

## PowerShell

All PowerShell must:

- Use Powershell 7 or higher.
- When possible, use `#Requires -Version 7`.
- Use `Set-StrictMode -Version Latest`.
- Use `$ErrorActionPreference = 'Stop'`.

## Application compatibility

Do not attempt to maintain any sort of application compatibility between different commits of the repo because this creates unwanted complexity.

## Platform compatibility

- Support Windows 11 x64 as the only development platform.
- Support Windows 11 x64 as the only target platform.
