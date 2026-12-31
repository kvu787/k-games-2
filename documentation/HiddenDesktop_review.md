# Review of HiddenDesktop

This is a review from 2026-12-31, at commit `2c206b6`. It covers:

- The module: [HiddenDesktop.psm1](../PowerShell/HiddenDesktop.psm1) and [HiddenProcess.cs](../PowerShell/HiddenProcess.cs)
- Its tests: [Test-HiddenDesktop.ps1](../PowerShell/Test-HiddenDesktop.ps1)
- The only script that uses it: [Test.ps1](../experiment/blender/k_games/Test.ps1), which tests the Blender add-on
- What agents read about it: the help, and "Programs that open windows" in [AGENTS.md](../AGENTS.md)
- The app that shows the problem with `dwm`: [main.cpp](../experiment/dwm-desktop-leak/main.cpp)

It replaces three earlier reviews. Their 15 fixed problems are listed [at the end](#fixed-earlier), and the full text is in `git show 2c206b6:documentation/HiddenDesktop_review.md`. Line numbers are from `2c206b6`.

## Result

The design is right, and the code that starts, waits for and ends programs is solid. All 24 tests of the module and all 10 tests of the add-on pass.

The open problems are about everything around that: programs that keep running unseen, effects on the rest of the PC, pictures that don't show what's going on, and instructions that leave out the main case. Nothing below is fixed yet.

| # | Problem | Priority | Where |
| --- | --- | --- | --- |
| 19 | Programs that a script starts keep running after `Dispose()` | High | Module |
| 24 | Every new hidden desktop slows down the user's own desktop | High | Module |
| 27 | Nothing explains how to look at a program that doesn't end | High | Help, AGENTS.md |
| 17 | Pictures of programs that use OpenGL are empty | High | Help, AGENTS.md |
| 26 | Direct3D tells programs that nobody can see them | Medium | Help |
| 28 | A picture doesn't show a message in front of the window | Medium | Module |
| 25 | A hidden program can lock the user's mouse into an area | Medium | Help |
| 29 | The app for the `dwm` problem starts without asking | Medium | App |
| 18 | `Save-HiddenWindow` has no test and no description | Medium | Tests, help |
| 16 | Importing the module from a second folder fails | Low | Module |
| 20 | Failed tests don't show why the test program failed | Low | Tests |
| 21 | No test notices if two of the flags are missing | Low | Tests |
| 22 | `Save-HiddenWindow` can't handle relative paths in the registry | Low | Module |
| 23 | The help for sending keys is too complicated | Low | Help |
| 30 | `Test.ps1` leaves empty environment variables behind | Low | `Test.ps1` |
| 31 | The example in AGENTS.md writes its files into the repo | Low | AGENTS.md |

Suggested order:

1. **Problems 19 and 24.** Both fixes are small, and were tried together: all 24 tests passed.
2. **The help and AGENTS.md:** 17, 18, 23, 25, 26, 27 and 31. This only changes text.
3. **The tests:** 18, 20 and 21, and one test each for 19 and 24.
4. **The rest:** 16, 22, 29 and 30. Each is a few lines.

Two things need a decision first: [how pictures should show messages](#28-a-picture-doesnt-show-a-message-in-front-of-the-window), and whether to add [a simpler function](#a-simpler-function-for-agents).

## Problems

### 19. Programs that a script starts keep running after `Dispose()`

The help says that everything the program starts belongs to it, and AGENTS.md says that it ends together with PowerShell. That's not true if PowerShell from the Microsoft Store is involved. That's the `pwsh` in PATH on this machine, and the one that agents use.

| Started program | What it starts | After `Dispose()` | With the fix |
| --- | --- | --- | --- |
| `pwsh` | Windows PowerShell, directly or with `Start-Process` | Keeps running | Ended |
| `cmd` | `pwsh` | Keeps running | Ended |
| Windows PowerShell | `pwsh` | Keeps running | Ended |

This is easy to run into. The module refuses batch files, so `pwsh -File Run.ps1` is the obvious way to start a program that has a script. If that program has a window, it keeps running where nobody can see it, until the user signs out. `WaitForExit` doesn't wait for it, and `Save-HiddenWindow` says that there's no visible window.

The earlier review said that there's no known simple fix. There is one. By default, Windows starts the children of Store apps [outside of the app's environment](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute), and they also leave the job then. One more attribute for `CreateProcessW` turns that off, for all descendants:

```csharp
const int PROC_THREAD_ATTRIBUTE_DESKTOP_APP_POLICY = 0x20012;
const int PROCESS_CREATION_DESKTOP_APP_BREAKAWAY_DISABLE_PROCESS_TREE = 0x2;
```

With it, all of these ended, and a picture of a window that a script had opened worked. `pwsh`, `python`, `winget`, `git`, `rustc` and `cmd` still started.

### 24. Every new hidden desktop slows down the user's own desktop

`HiddenProcess.cs`, lines 70 and 256. Each object creates the desktop, and the desktop disappears when the last object is disposed. Windows' window manager (`dwm`) keeps something of each desktop that disappeared, until the user signs out. It then needs more time for everything that changes on the screen.

After a night of stress tests, which started thousands of programs, everything on the user's screen stuttered. Signing out fixed it:

| `dwm`, for each image in which something was redrawn | Before signing out | After signing out |
| --- | --- | --- |
| Checking what covers what | 1.9 ms | 0.03 ms |
| Whole image | 4.4 ms | 0.34 ms |

The user's monitors run at 240 Hz, which leaves 4.17 ms for each image.

This is a bug in Windows, and only the desktops cause it. Programs, windows and pictures don't. It was measured on build 26300.10251. [main.cpp](../experiment/dwm-desktop-leak/main.cpp) shows it without the module, by creating and closing empty desktops while it moves a small window. About 3000 desktops had already been there before this run:

| | Memory of `dwm` | Time for each image | Images per second |
| --- | --- | --- | --- |
| Start | 376.7 MB | 1.93 ms | 240 |
| Control: the same calls, but the desktop stays open | 376.7 MB | 1.95 ms | 239 |
| 1000 desktops | 389.0 MB | 2.59 ms | 240 |
| 2000 desktops | 402.1 MB | 4.86 ms | 193 |
| 3000 desktops | 414.2 MB | 13.45 ms | 95 |
| 4000 desktops | 427.1 MB | 45.32 ms | 35 |
| 5000 desktops | 441.0 MB | 5948.19 ms | 0 |

Normal use is far away from that, but work on the module isn't:

| What | Desktops now | With the fix |
| --- | --- | --- |
| One run of `Test-HiddenDesktop.ps1`, with 54 starts | About 33 | 5 |
| One run of `Test.ps1` | 1 | 1 |
| One command of an agent | 1 for each program | 1 |

Fix: keep the handle of the desktop in a static field, and never close it. Each PowerShell then creates only one desktop, however many programs it starts.

```csharp
static IntPtr desktop;
// In Start:
if (desktop == IntPtr.Zero) desktop = CreateDesktopW(desktopName, IntPtr.Zero, IntPtr.Zero, 0, GENERIC_ALL, IntPtr.Zero);
```

After 800 starts with it, the memory of `dwm` was the same, and its time was within the variation.

AGENTS.md should also say that nobody should run loops with hundreds of hidden programs. Today, only this document does.

### 27. Nothing explains how to look at a program that doesn't end

The main reason for the module is a program with a window, and most of those run until somebody closes them. The only example, in AGENTS.md and in the help, waits for a minute and then throws an error. An agent that follows it learns nothing about the program. It has to find out by itself that:

- It has to wait before it takes a picture. Right after the start, the error is "The program has no visible window."
- It should take a picture when the time is over. C++ programs in a debug build open a "Debug Error!" message when they call `abort()`, for example, and then wait forever. A picture shows that immediately.
- `Dispose()` is the normal way to end such a program.

Fix: add a second example that starts a program, waits for a few seconds, saves a picture and disposes it. `Save-HiddenWindow` could also wait by itself, for up to 10 seconds, until there's a window.

### 17. Pictures of programs that use OpenGL are empty

`Save-HiddenWindow` saves the title bar and an empty area, without an error. Blender uses OpenGL by default on this machine, so this affects the program that agents use the most here.

| Blender 5.2.6, after 7 seconds | Colors in the picture |
| --- | --- |
| Default | 1 |
| `--gpu-backend vulkan` | 645 |

Fix: say in the help and in AGENTS.md that pictures of OpenGL programs are empty. Blender should take the picture itself, like the tests of the add-on do, or run with `--gpu-backend vulkan`.

### 26. Direct3D tells programs that nobody can see them

The help says that windows "draw as usual, also with Direct3D 12". But `Present` returned `DXGI_STATUS_OCCLUDED` (`0x087A0001`) for each of 672 images. This was tested with Direct3D 11, and `Present` is the same function for Direct3D 12.

It isn't an error, so programs that only check for errors work, such as `spin-car` and `cpp-demo`. But a program that follows the usual advice and pauses while it's covered stops drawing. In a test, one drew 1 image in 2 seconds.

Fix: add it to the list of differences in the help.

### 28. A picture doesn't show a message in front of the window

`HiddenProcess.cs`, lines 203 to 221. `Save-HiddenWindow` only takes the largest window. If a program shows an error message in front of its main window, the picture shows a normal main window, and nothing says that there's a message. That's often the reason why a program doesn't continue.

There are two ways to fix it:

- **Return the titles and sizes of all visible windows**, and still save the largest one. That's the smaller change, and enough to notice the message. This is the recommended one.
- **Save a picture of each window.** That shows the text of the message too, but the function then writes several files.

### 25. A hidden program can lock the user's mouse into an area

The header says that the user's mouse can't get in the way of the tests. The other direction isn't protected: when a hidden program called `ClipCursor`, the area for the mouse changed on the user's own desktop. Games with a first-person view usually do that.

| What a hidden program tried | Result |
| --- | --- |
| `ClipCursor` | Works, and affects the user |
| `RegisterHotKey` | Works. Whether the user's key press would arrive wasn't tested |
| Opening the speakers | Works, so the user hears its sound |
| `SetCursorPos`, `GetCursorPos` | Fails |
| Busy cursor on the user's desktop during a start | Doesn't appear |

Nothing in the repo uses `ClipCursor` today, and neither does the Windows code of Blender. There's no simple way to block it, so the help should mention it, together with the sound.

### 29. The app for the `dwm` problem starts without asking

`experiment/dwm-desktop-leak/main.cpp`. Without an argument, it creates 5000 desktops, and the screen can stutter until the user signs out. An agent that builds and tries out programs in the repo could do that by accident.

Fix: without an argument, only print what it does and how to start it.

It also puts its window on the left-most monitor, even if that's the primary one. AGENTS.md doesn't allow that. On this machine, it isn't the primary one.

### 18. `Save-HiddenWindow` has no test and no description

`HiddenDesktop.psm1`, lines 133 to 137. All 24 tests still pass if the function always throws an error, or if the module doesn't export it.

`Get-Help Save-HiddenWindow` only shows the parameters, because the comment has no `.SYNOPSIS`. So agents don't learn that it takes the largest window, that it saves a PNG file, and that they have to wait first.

Fix: add `.SYNOPSIS` and an example. A test with a red window from Windows Forms that checks the color in the middle worked. The comment at the top of `Test-HiddenDesktop.ps1` says that it never opens a window, so that has to change too.

### 16. Importing the module from a second folder fails

`HiddenDesktop.psm1`, line 21. If the same PowerShell imports the module from two folders, the second import says "HiddenProcess.cs has changed", even if the files are identical. It happens when someone runs `Test.ps1` from two worktrees in the same terminal. Agents use a new PowerShell for each command, so it doesn't affect them.

The reason is `Add-Type -LiteralPath`, which treats the same code in another file as different. With `-TypeDefinition`, only the code matters:

```powershell
Add-Type -TypeDefinition (Get-Content -LiteralPath (Join-Path $PSScriptRoot 'HiddenProcess.cs') -Raw)
```

The test "A changed module asks for a new PowerShell" hides this. It copies the module to another folder, and that alone causes the error. It also needs a check that imports an unchanged copy. That one has to use `Copy-Item`, because one more line break at the end already counts as a change.

### 20. Failed tests don't show why the test program failed

`Test-HiddenDesktop.ps1`, line 45. `Invoke-Probe` ignores the exit code and the error output, and the folder with both is deleted afterwards. So a failed test often only says "Got '' instead of ...". Fix: if the exit code isn't 0, throw an error with both.

### 21. No test notices if two of the flags are missing

All tests still pass without these:

- **`CREATE_NO_WINDOW`**, which keeps programs out of the user's terminal. `GetConsoleProcessList` returns 1 with the flag, and 2 without it.
- **`JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`**, which ends crashed programs in less than 0.1 seconds. Without it, that took 1.2 to 1.7 seconds. The test allows 10.

### 22. `Save-HiddenWindow` can't handle relative paths in the registry

`HiddenDesktop.psm1`, line 143. If the current location is `HKCU:\`, a relative path fails with "The directory HKEY_CURRENT_USER ... does not exist". `Start-OnHiddenDesktop` uses the last folder on a drive then. It's only worth fixing if both can share a small function.

### 23. The help for sending keys is too complicated

`HiddenDesktop.psm1`, lines 90 and 91. The help says to switch a new thread to the desktop with `SetThreadDesktop`. That works, but isn't needed: `OpenDesktopW`, `EnumDesktopWindows` and `PostMessageW` are enough. It should also say that `WM_CLOSE` closes a program normally this way.

### 30. `Test.ps1` leaves empty environment variables behind

`Test.ps1`, line 93. Variables that didn't exist before exist afterwards, with no text in them, because PowerShell turns `$null` into an empty text for `SetEnvironmentVariable`. This affects `BLENDER_USER_RESOURCES` and `K_GAMES_SCREENSHOTS`, if someone runs the script in their own terminal. Blender and the tests treat an empty variable like a missing one, so it's harmless today.

Fix: `Set-Item -LiteralPath "Env:$name" -Value $before[$name]`, which removes the variable for `$null`.

### 31. The example in AGENTS.md writes its files into the repo

It uses `output.txt` and `errors.txt` in the current folder, which is usually the root of the repo. `.gitignore` doesn't have them, so an agent could commit them. Fix: use a path in the temporary folder.

## Is the design right?

Yes. A program can only get another desktop through `CreateProcessW`, so the C# is needed. The job is needed to clean up, and the thread lock is needed for the error mode. A rewrite isn't worth it.

### A separate window station

This is the only real alternative. A window station contains desktops, and the user's one is called `WinSta0`. The module could create its own for the hidden desktop. An earlier review rejected that without testing much, so this one tried it:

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

The review recommends staying with the current design. Pictures are the only way to see what a Direct3D program shows, and this repo is about games. With the fix for problem 24, the biggest advantage of the other design is gone. It would be the better choice if only Blender needed the module.

### A simpler function for agents

Most agents want the same thing: start a program, give it some time, and learn what happened. Today that takes a `try`, a `finally`, a timeout and `Dispose()`, and each of them can be forgotten.

One function of about 25 lines could do all of it: wait with a time limit, always clean up, return the exit code or that the time was over, and save a picture in that case. It would replace the example in AGENTS.md and most of problem 27. `Start-OnHiddenDesktop` would stay, because `Test.ps1` runs several programs at once.

This is a new feature and not a fix, so it's a decision for the user. The review recommends it, but only after problems 19 and 24.

### What could be removed

- **The code for other window stations** (`GetWindowStation` and its test): only services need it, and nothing here runs as one. It's about 10 lines, so the gain is small.
- **The two settings that turn off crash reports:** without the one for the job, a crashed console program still ended by itself after 1.6 seconds, and the event log then said where it had crashed. With it, only the exit code is left. A program with a window wasn't tested, because its message could have opened on the user's desktop. The review recommends keeping them.

## What hidden windows can and can't do

| What | Result |
| --- | --- |
| Drawing with Direct3D, Vulkan and OpenGL | Works, also with VSync. See problem 26 |
| Pictures with `PrintWindow` and `PW_RENDERFULLCONTENT` (2) | Work, except for OpenGL |
| Pictures by copying the screen | Fail |
| Keys with `PostMessageW` | Work |
| Keys and mouse with `SendInput` | Fail with "Access is denied" (5) |
| Activation and keyboard focus | The window gets both |
| `GetForegroundWindow` | Returns nothing, so games that pause in the background can't be tested |
| Clipboard | It's the user's clipboard, in both directions |
| Mouse, hotkeys and sound | See problem 25 |

## Programs that can still open a window on the user's desktop

- **Programs that only allow one instance**, if the user already has one open.
- **Programs that start a console program in a new console.** According to the [source code of Windows Terminal](https://github.com/microsoft/terminal/blob/main/src/server/IoDispatchers.cpp), Windows can open a terminal for any new console that's visible, and doesn't look at the desktop. Most programs with a window cause it whenever they start a console program. Blender doesn't, because it's a console program itself.
- **Maybe apps from the Microsoft Store with a window, and programs that are started through COM.** Windows starts those itself.

None of this was tested, because it could have opened windows on the user's desktop.

## Smaller points

- **`winget`:** lines 14 and 15 of `HiddenDesktop.psm1` say that it doesn't start. It did fail before the last restart of the machine, and works since then, with the same module. The reason isn't known. Windows Terminal had the same error, and wasn't tested again because it opens a window.
- **Edges of pictures:** they have black lines of about 7 pixels at the left, right and bottom, where Windows has invisible borders.
- **Minimized windows:** the picture only shows the title bar, with 237x39 pixels.
- **Time limits in the tests:** `Test-HiddenDesktop.ps1` starts other PowerShells in lines 107, 187, 218 and 326, and waits for them forever. Three tests also depend on 200 to 500 ms, so they could fail on a very busy PC.
- **Load on the PC:** `Test.ps1` starts 8 Blender processes at once with normal priority. A lower one could keep the PC smoother during that time. That wasn't measured.
- **`cpp-demo`:** its `Build.ps1` runs a test that opens a full-screen window on the user's desktop. It's the only other test like that in the repo, and might work with the module. That wasn't tried.

These are known, and not worth fixing:

- **Batch files earlier in PATH:** if PATH has `tool.cmd` in one folder and `tool.exe` in a later one, `tool` gives the error for batch files. The full path of the `.exe` works.
- **Batch files with a space at the end:** `'.\tool.cmd '` gets past the check for batch files, and runs.
- **Long paths:** a program with a path of more than about 260 characters only starts with `\\?\` in front of it.
- **Other runspaces:** without importing the module there, Ctrl+C can't interrupt `WaitForExit`.
- **Folder of the add-on tests:** `k_games-...` stays in the temporary folder if PowerShell is killed while `Test.ps1` runs.

## How it was reviewed

Two reviews were done separately and then compared. One of the reviewers didn't know the code or the earlier reviews, and wrote down the findings before reading this document. Every problem was reproduced, except where the text says otherwise. Problems 18, 20, 21 and 29 come from reading the code and from earlier tests.

| Check | Result |
| --- | --- |
| Tests of the module | 24 of 24 passed, in 6 seconds |
| Tests of the module with the fixes for 19 and 24 | 24 of 24 passed |
| Tests of the add-on | 10 of 10 passed, in 126 seconds |
| Quoting of 20,000 random arguments | All came back exactly |
| `dwm`, checking what covers what | 0.03 to 0.05 ms before this review, 0.03 to 0.04 ms after it |

These are from the earlier reviews, and the code hasn't changed since then:

- **Open files:** none in 196 rounds of `WaitForExit`, and none of 6539 files in 218 runs of `Dispose()`.
- **Threads:** 951 starts and ends from two threads had no errors.
- **Leaks:** the number of handles stayed the same after 300 starts, 100 failed starts and 60 pictures.
- **End of PowerShell:** the hidden program ended when PowerShell was killed.
- **Ctrl+C:** a real one stopped `WaitForExit` immediately, and `Test.ps1` returned 1.
- **Broken copies:** the tests noticed 15 of 17 deliberately broken copies of the code. The other two are problem 21.

Don't repeat the ones with hundreds of starts before problem 24 is fixed.

## Fixed earlier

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
