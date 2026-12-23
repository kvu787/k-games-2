# Description

This repo will contain some of the games I make.

I plan to develop the latest versions of Veehiicuul and Automatou in here.

# Motivation

This repo aims to minimize dependencies on things like game engines and UI frameworks like Unreal,
Unity, Godot, WPF, Dear ImGui, SDL, Electron, etc.

This decision was primarily motivated by my experience working with those dependencies, but here are a summary of the reasons:

- Agents are now good enough to help me handle the significantly increased learning and development burden of using lower-level APIs.
- Maintain precise control over window behavior, input latency, vsync behavior.
- Avoid memory performance issues and frametime spikes caused by garbage collection.
- Reduce annoying bugs and quirks caused by dependencies.
- Reduce opinionated workflows and fundamental design decisions that I don't like that are imposed by dependencies.
- Reduce maintenance burden, bugs, churn, etc introduced by new versions of dependencies that don't benefit my specific usage.
- Make it easier to configure a non-disruptive agent workflow.
- Make it easier to understand concepts and code that I am interested in and/or that are relevant to my usage.
- Achieve consistent frametimes of 0.5 milliseconds or less.
- Use a simple custom pixel font and GUI that is GPU-accelerated.
- Use a minimally buffered input-to-display pipeline to minimize input latency.
- Experiment with a primarily Rust stack.

# Stuff that the development machine should have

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

# Development rules

## Style

- For single and double quotes, only use the ASCII forms: `'`, `"`
- Never use these: `“`, `”`, `‘`, `’`, etc.

# OS shell

- Use PowerShell.
- Avoid Command Prompt.
  - Exception 1: Use Command Prompt when strictly necessary.
  - Exception 2: Use Command Prompt `*.cmd` files when creating a convenient way for users to run something by simply double-clicking a `*.cmd` file from File Explorer.
    - Even in this case, the `*.cmd` file should, when possible, simply wrap a PowerShell script file or otherwise minimize the amount of logic in the `*.cmd` file.
- Unless strictly necessary, avoid other shells such as Bash, Zsh, sh, etc.

## PowerShell

All PowerShell must:

- Use Powershell 7 or higher.
- Use `#Requires -Version 7`.
- Use `Set-StrictMode -Version Latest`.
- Use `$ErrorActionPreference = 'Stop'`.

## Application compatibility

Do not attempt to maintain any sort of application compatibility between different commits of the repo because this creates unwanted complexity.

## Platform compatibility

- Support Windows 11 x64 as the only development platform.
- Support Windows 11 x64 as the only target platform.

# License

- This repo is free software under the GNU General Public License, version 3 or (at your option) any later version.
- SPDX license identifier = `GPL-3.0-or-later`
- See [LICENSE](LICENSE)
