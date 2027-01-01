# Review of HiddenDesktop

This is a review from 2026-12-31, and what was done about it. It covers:

- The module: [HiddenDesktop.psm1](../tool/HiddenDesktop/HiddenDesktop.psm1) and [HiddenProcess.cs](../tool/HiddenDesktop/HiddenProcess.cs)
- Its tests: [Test-HiddenDesktop.ps1](../tool/HiddenDesktop/Test-HiddenDesktop.ps1)
- The only script that used it at that time: [Test.ps1](../experiment/blender/k_games/Test.ps1), which tests the Blender add-on
- What agents read about it: the help, and "Programs that open windows" in [AGENTS.md](../AGENTS.md)
- The app that shows the problem with `dwm`: [main.cpp](../experiment/dwm-desktop-leak/main.cpp)

## Result

The design is right. The review found 16 problems, and 15 of them are [fixed](#fixed-problems). The other one isn't worth fixing.

These changes matter the most:

- **Everything ends now.** Programs that a script started could keep running unseen until the user signed out.
- **The user's screen stays fast.** Each PowerShell creates one hidden desktop now, instead of one for each program.
- **Agents have a simple function.** `Invoke-OnHiddenDesktop` runs a program for some seconds, and returns what happened. If the program doesn't end, it saves a picture, returns the titles of all windows, and cleans up.
- **Empty pictures aren't silent anymore.** `Save-HiddenWindow` shows a warning, for example for programs that use OpenGL.

Since then, [Build.ps1](../perf-experiments/cpp-demo/Build.ps1) of `cpp-demo` also uses the module. With `-Test`, it runs 12 tests. Two of the test programs open windows, and one of them covers the whole screen. They used to do that on the user's desktop.

| Check after the fixes | Result |
| --- | --- |
| Tests of the module | 34 of 34 passed, in 10 seconds |
| Tests of the Blender add-on | 10 of 10 passed, in 127 seconds |
| New tests against broken copies of the module | They noticed all 6 |
| 100 pictures in a row | All were right |
| Handles and GDI objects of PowerShell after 60 more pictures | 1 more handle, and the same number of GDI objects |
| A C++ program with a "Debug Error!" message in front of its window | `Invoke-OnHiddenDesktop` returned both windows |

## What's left

- **Relative paths in the registry (problem 22):** if the current location is `HKCU:\`, `Save-HiddenWindow` and the folder of `Invoke-OnHiddenDesktop` can't handle relative paths. `Start-OnHiddenDesktop` uses the last folder on a drive then. It's unlikely that anyone runs into this.
- **Edges of pictures:** they have black lines of about 7 pixels at the left, right and bottom, where Windows has invisible borders.
- **Minimized windows:** the picture only shows the title bar, with 237x39 pixels.
- **Time limits in the tests:** `Test-HiddenDesktop.ps1` starts other PowerShells and waits for them forever. Three tests also depend on 200 to 500 ms, so they could fail on a very busy PC.
- **Load on the PC:** `Test.ps1` starts 8 Blender processes at once with normal priority. A lower one could keep the PC smoother during that time. That wasn't measured.

These are known, and not worth fixing:

- **Batch files earlier in PATH:** if PATH has `tool.cmd` in one folder and `tool.exe` in a later one, `tool` gives the error for batch files. The full path of the `.exe` works.
- **Batch files with a space at the end:** `'.\tool.cmd '` gets past the check for batch files, and runs.
- **Long paths:** a program with a path of more than about 260 characters only starts with `\\?\` in front of it.
- **Other runspaces:** without importing the module there, Ctrl+C can't interrupt `WaitForExit`.
- **Folder of the add-on tests:** `k_games-...` stays in the temporary folder if PowerShell is killed while `Test.ps1` runs.

## Hidden desktops slow down the screen

This is a bug in Windows. Its window manager (`dwm`) keeps something of each desktop that disappeared, until the user signs out. It then needs more time for everything that changes on the screen.

After a night of stress tests, which started thousands of programs, everything on the user's screen stuttered. Signing out fixed it:

| `dwm`, for each image in which something was redrawn | Before signing out | After signing out |
| --- | --- | --- |
| Checking what covers what | 1.9 ms | 0.03 ms |
| Whole image | 4.4 ms | 0.34 ms |

The user's monitors run at 240 Hz, which leaves 4.17 ms for each image.

Only the desktops cause it. Programs, windows and pictures don't. It was measured on build 26300.10251. [main.cpp](../experiment/dwm-desktop-leak/main.cpp) shows it without the module, by creating and closing empty desktops while it moves a small window. About 3000 desktops had already been there before this run:

| | Memory of `dwm` | Time for each image | Images per second |
| --- | --- | --- | --- |
| Start | 376.7 MB | 1.93 ms | 240 |
| Control: the same calls, but the desktop stays open | 376.7 MB | 1.95 ms | 239 |
| 1000 desktops | 389.0 MB | 2.59 ms | 240 |
| 2000 desktops | 402.1 MB | 4.86 ms | 193 |
| 3000 desktops | 414.2 MB | 13.45 ms | 95 |
| 4000 desktops | 427.1 MB | 45.32 ms | 35 |
| 5000 desktops | 441.0 MB | 5948.19 ms | 0 |

The module now keeps its desktop open until PowerShell ends. After 800 starts in one PowerShell, the memory of `dwm` was the same, and its time was within the variation.

| What | Desktops before | Desktops now |
| --- | --- | --- |
| One run of `Test-HiddenDesktop.ps1` | About 33 | 5 |
| One run of `Test.ps1` | 1 | 1 |
| One command of an agent | 1 for each program | 1 |

There's still one for each PowerShell, so nobody should use the module from hundreds of them. AGENTS.md says that now.

## Pictures of programs that use OpenGL

`PrintWindow` returns an empty window for them, without an error. Blender uses OpenGL by default on this machine, but there are two ways to get a picture of it:

| Way | Good for | Drawback |
| --- | --- | --- |
| `--gpu-backend vulkan`, and then `Save-HiddenWindow` or `Invoke-OnHiddenDesktop` | Almost everything | It doesn't show problems that only happen with OpenGL |
| `bpy.ops.screen.screenshot` | Seeing what OpenGL really draws. The add-on tests do this | It needs a Python script, and Blender still has to respond |

`test_window.py` of the add-on also passed with Vulkan.

There's no way like that for all OpenGL programs. With a small test program and the NVIDIA driver, none of these worked:

- **`PrintWindow`** with the flags 0 to 3, with one or two buffers, with `PFD_SUPPORT_COMPOSITION` and `PFD_SWAP_COPY`, and with a layered window.
- **`Windows.Graphics.Capture`:** it says that the size of the window is 0x0. That's also the case for Direct3D programs, so it doesn't work on hidden desktops at all.
- **The Intel chip:** the environment variable `SHIM_MCCOMPAT` had no effect. The program still used the NVIDIA one.

These might work, but weren't tried:

- **A setting of the NVIDIA driver:** "Vulkan/OpenGL present method" can use DXGI, which `PrintWindow` can capture.
- **A software version of OpenGL, such as Mesa:** `PrintWindow` could capture the old one from Windows (1.1), which Blender can't use.

Blender is the only OpenGL program in this repo, so neither is needed. `Save-HiddenWindow` shows a warning if everything inside the window has the same color. That was the case for Blender and for the test program. Pictures of Blender with Vulkan and of `spin-car` have more than 1000 colors.

## Is the design right?

Yes. A program can only get another desktop through `CreateProcessW`, so the C# is needed. The job is needed to clean up, and the thread lock is needed for the error mode. A rewrite isn't worth it.

### A separate window station

This is the only real alternative. A window station contains desktops, and the user's one is called `WinSta0`. The module could create its own for the hidden desktop:

| | Now | Own window station |
| --- | --- | --- |
| `dwm` keeps something of each desktop | Yes | No, 0 KB after 200 desktops |
| The 10 tests of the add-on | Pass in 126 seconds | Pass in 129 seconds, also with right screenshots |
| `Save-HiddenWindow` | Works, except for OpenGL | Always black |
| Dialogs from Windows Forms | Work | Fail with an error |
| Mouse area and hotkeys | Can affect the user | Can't |
| Clipboard | Shared with the user | Its own, according to the documentation |
| Terminals on the user's desktop | [Possible](#programs-that-can-still-open-a-window-on-the-users-desktop) | Not possible, according to the source code of Windows Terminal |
| Sound | The user hears it | The user hears it |

Windows doesn't treat windows there as visible, and `SetUserObjectInformationW` can't change that. So Windows never draws them for a picture.

The review recommends staying with the current design. Pictures are the only way to see what a Direct3D program shows, and this repo is about games. It would be the better choice if only Blender needed the module.

### What could be removed

- **The code for other window stations** (`GetWindowStation` and its test): only services need it, and nothing here runs as one. It's about 10 lines, so the gain is small.
- **The two settings that turn off crash reports:** without the one for the job, a crashed console program still ended by itself after 1.6 seconds, and the event log then said where it had crashed. With it, only the exit code is left. A program with a window wasn't tested, because its message could have opened on the user's desktop. The review recommends keeping them.

## What hidden windows can and can't do

| What | Result |
| --- | --- |
| Drawing with Direct3D, Vulkan and OpenGL | Works, also with VSync |
| `Present` of Direct3D | Works, but returns `DXGI_STATUS_OCCLUDED` (`0x087A0001`). Programs that pause while they're covered stop drawing: one only drew 1 image in 2 seconds |
| Pictures with `PrintWindow` and `PW_RENDERFULLCONTENT` (2) | Work, except for OpenGL |
| Pictures by copying the screen | Fail |
| Keys with `PostMessageW` | Work |
| Closing a window with `WM_CLOSE` | Works |
| Keys and mouse with `SendInput` | Fail with "Access is denied" (5) |
| Activation and keyboard focus | The window gets both |
| `GetForegroundWindow` | Returns nothing, so games that pause in the background can't be tested |
| Clipboard | It's the user's clipboard, in both directions |
| `ClipCursor` | Works, and limits the user's mouse too. Games with a first-person view usually call it. Nothing in the repo does today |
| `RegisterHotKey` | Works. Whether the user's key press would arrive wasn't tested |
| `SetCursorPos`, `GetCursorPos` | Fail |
| Sound | The user hears it |
| Busy cursor on the user's desktop during a start | Doesn't appear |

## Programs that can still open a window on the user's desktop

- **Programs that only allow one instance**, if the user already has one open.
- **Programs that start a console program in a new console.** According to the [source code of Windows Terminal](https://github.com/microsoft/terminal/blob/main/src/server/IoDispatchers.cpp), Windows can open a terminal for any new console that's visible, and doesn't look at the desktop. Most programs with a window cause it whenever they start a console program. Blender doesn't, because it's a console program itself.
- **Maybe apps from the Microsoft Store with a window, and programs that are started through COM.** Windows starts those itself.

None of this was tested, because it could have opened windows on the user's desktop.

## How it was reviewed

Two reviews were done separately and then compared. One of the reviewers didn't know the code or the earlier reviews, and wrote down the findings before reading this document.

These checks were done before the fixes, and weren't repeated for them:

- **Quoting:** 20,000 random arguments all came back exactly.
- **Open files:** none in 196 rounds of `WaitForExit`, and none of 6539 files in 218 runs of `Dispose()`.
- **Threads:** 951 starts and ends from two threads had no errors.
- **Leaks:** the number of handles stayed the same after 300 starts, 100 failed starts and 60 pictures.
- **End of PowerShell:** the hidden program ended when PowerShell was killed.
- **Ctrl+C:** a real one stopped `WaitForExit` immediately, and `Test.ps1` returned 1.

## Fixed problems

The full descriptions of 16 to 31 are in `git show 8ac8cfd:documentation/HiddenDesktop_review.md`, and the ones of 1 to 15 in `git show 2c206b6:documentation/HiddenDesktop_review.md`.

| # | Problem | Fixed in |
| --- | --- | --- |
| 1 | Programs that read input hung until the timeout | `0d25896` |
| 2 | `WaitForExit()` without a number didn't wait | `3161eca` |
| 3 | `-ArgumentList $null` passed one empty argument | `e85336c` |
| 4 | A test that timed out could count as passed | `7dd516b`, `eeaf6cf` |
| 5 | Output could be lost without an error | `c60e76e` |
| 6 | Arguments to `.cmd` and `.bat` files could run as commands | `e85336c` |
| 7 | Programs weren't looked up only in PATH | `e85336c`, `8381ca8` |
| 8 | Errors at the start didn't name the program | `e85336c` |
| 9 | A changed module couldn't be reloaded in the same session | `b882e75` |
| 10 | Starting two programs at the same moment failed | `920a0f0` |
| 11 | With too many processes, nothing got cleaned up | `d053dd8` |
| 12 | Programs inherited files that had nothing to do with them | `fbecbc7` |
| 13 | If PowerShell was killed during a start, the program could stay behind | `fbecbc7` |
| 14 | After Ctrl+C, `Test.ps1` reported success | `2a7d55c` |
| 15 | AGENTS.md didn't say enough to use the module | `e9ba466`, `06c5a53` |
| 16 | Importing the module from a second folder failed | `f32016f` |
| 17 | Pictures of programs that use OpenGL were empty, without a warning | `035e6ec`, `ddbdcec` |
| 18 | `Save-HiddenWindow` had no test and no description | `035e6ec` |
| 19 | Programs that a script started kept running after `Dispose()` | `8c47067` |
| 20 | Failed tests didn't show why the test program failed | `d3fb548` |
| 21 | No test noticed if two of the flags were missing | `d3fb548` |
| 23 | The help for sending keys was too complicated | `5b1e235` |
| 24 | Every new hidden desktop slowed down the user's own desktop | `7deb712`, `ddbdcec` |
| 25 | The help didn't say that programs can limit the user's mouse | `5b1e235` |
| 26 | The help didn't say that Direct3D tells programs that nobody can see them | `5b1e235` |
| 27 | Nothing explained how to look at a program that doesn't end | `0bb2286`, `ddbdcec` |
| 28 | Nothing showed that there's a message in front of the window | `035e6ec` |
| 29 | The app for the `dwm` problem started without asking | `390c1f8` |
| 30 | `Test.ps1` left empty environment variables behind | `e5ae1b2` |
| 31 | The example in AGENTS.md wrote its files into the repo | `ddbdcec` |
