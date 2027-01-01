# For agents only

## Ignore

You must ignore everything under:

- `documentation\human\`
- `experiment\`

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
    - However, a problem I've observed is that sometimes agents reuse old branches or worktrees.
    - Another problem is that sometimes agents create a worktree but not a new branch and instead use Git's weird "detached" thing.
    - So, when creating a new worktree for a new session, you must:
      - Never reuse an old branch+worktree.
      - Always create a proper branch.
      - Create a name that is human-readable and uses a UUID, and use that exact name for both the worktree folder and the branch.

## Non-disruptive workflow

Assume the user is actively using the PC at all times.

The agent must avoid disrupting the user's use of the PC without explicit permission.

However, the potential for disruption must not discourage the agent from pursuing an otherwise
preferable workflow. In particular, the agent must not skip or compromise testing, verification,
debugging, or other useful work simply to avoid requesting permission.

When an equally effective, non-disruptive workflow is available, prefer it.

When a preferred workflow involves potentially disruptive actions, the agent must:

1. Pause before performing those actions.
2. Explain what it intends to do, why it is beneficial, how it may disrupt the user, and
   approximately how long it will take.
3. Request and receive explicit permission before proceeding.

Permission may cover a clearly defined sequence of actions. The agent must request additional
permission if the scope of the disruption materially changes.

The agent may continue independent, non-disruptive work while awaiting permission.

After completing an approved disruptive workflow, promptly restore any temporary changes to the
user's environment.

### Potentially disruptive actions

These include, but are not limited to:

- Creating or displaying visible windows, even temporarily.
- Changing window focus, foreground order, position, or size.
- Generating synthetic mouse, keyboard, or gamepad input.
- Moving, hiding, capturing, or confining the mouse cursor.
- Intercepting or interfering with the user's physical input.
- Entering fullscreen mode or changing display settings.
- Playing audible sound or triggering controller vibration.
- Modifying the system clipboard.
- Temporarily changing system-wide settings.
- Consuming enough CPU, GPU, memory, or disk resources to materially degrade system responsiveness.

These rules apply equally to direct actions and indirect side effects of commands, scripts,
applications, automated tests, and other tools invoked by the agent.

When reasonably uncertain whether an action will be disruptive, treat it as potentially disruptive.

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
  - Extract into `%UserProfile%\program`
- DirectXMath
  - https://github.com/microsoft/DirectXMath
  - Clone into `%UserProfile%\RepositoryExternal`
- LLVM
  - Download and install the Windows x64 MSI from https://github.com/llvm/llvm-project/releases
  - Not all releases have an MSI for Windows x64, so use the latest one that does
  - After running the MSI, ensure these are added to PATH:
    - `C:\Program Files\LLVM\bin`
    - `%UserProfile%\AppData\Local\Python\pythoncore-3.15-64`
- Microsoft GameInput
  - Download from https://www.nuget.org/packages/Microsoft.GameInput
  - Extract into `%UserProfile%\program`
- Microsoft PIX
  - Download and install the MSI from https://devblogs.microsoft.com/pix/download/
- Microsoft Sysinternals
  - Download SysinternalsSuite.zip from https://learn.microsoft.com/en-us/sysinternals/downloads/
  - Extract into `%UserProfile%\program`
- Nvidia FrameView
  - Download and install from https://www.nvidia.com/en-us/geforce/technologies/frameview/
- Nvidia Streamline
  - Download the ZIP from https://github.com/NVIDIA-RTX/Streamline/releases
  - Extract into `%UserProfile%\program`
- PowerShell 7 or newer
- PresentMon CLI
  - Download the x64 EXE from https://github.com/GameTechDev/PresentMon/releases
  - Copy into `%UserProfile%\program`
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

All PowerShell code must:

- Use PowerShell 7 or higher.
- When possible, use `#Requires -Version 7`.
- Use `Set-StrictMode -Version Latest`.
- Use `$ErrorActionPreference = 'Stop'`.

## Application compatibility

Do not attempt to maintain any sort of application compatibility between different commits of the repo because this creates unwanted complexity.

## Platform compatibility

- Support Windows 11 x64 as the only development platform.
- Support Windows 11 x64 as the only target platform.
