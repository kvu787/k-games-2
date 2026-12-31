# Review of HiddenDesktop.psm1

This is a review of [HiddenDesktop.psm1](../PowerShell/HiddenDesktop.psm1) from 2026-12-31, at commit `2d6e15d`. It also covers [Test.ps1](../experiment/blender/k_games/Test.ps1), which is the only script that uses the module, and the section "Programs that open windows" in [AGENTS.md](../AGENTS.md), which tells agents to use it. Line numbers are from that commit, and belong to the module unless the text says otherwise. The review itself changed nothing. All 15 problems were fixed afterwards, so the text describes how it was before. [What was fixed](#what-was-fixed) says what's different from the suggestions here, and what's left.

Afterwards, `main` was merged into the branch with the fixes. It had moved the C# into [HiddenProcess.cs](../PowerShell/HiddenProcess.cs) and added `Save-HiddenWindow`. A third review looked at the result, and [what it found](#third-review-after-the-merge) isn't fixed yet.

The module does its main job: programs open on the hidden desktop, and they're cleaned up afterwards. Most of the problems are about what happens around that: programs that wait for input, calls that look like .NET's but work differently, and test results that can be wrong.

| # | Problem | Priority | Fixed in |
| --- | --- | --- | --- |
| 1 | Programs that read input hang until the timeout | High | `0d25896` |
| 2 | `WaitForExit()` without a number doesn't wait | High | `3161eca` |
| 3 | `-ArgumentList $null` passes one empty argument | Medium | `e85336c` |
| 4 | A test that timed out can count as passed | High | `7dd516b`, `eeaf6cf` |
| 5 | Output can be lost without an error | Medium | `c60e76e` |
| 6 | Arguments to `.cmd` and `.bat` files can run as commands | Low | `e85336c` |
| 7 | Programs aren't looked up only in PATH | Medium | `e85336c`, `8381ca8` |
| 8 | Errors at the start don't name the program | Medium | `e85336c` |
| 9 | A changed module can't be reloaded in the same session | Low | `b882e75` |
| 10 | Starting two programs at the same moment fails | Low | `920a0f0` |
| 11 | With too many processes, nothing gets cleaned up | Low | `d053dd8` |
| 12 | Programs inherit files that have nothing to do with them | Low | `fbecbc7` |
| 13 | If PowerShell is killed during a start, the program can stay behind | Low | `fbecbc7` |
| 14 | After Ctrl+C, `Test.ps1` reports success | Medium | `2a7d55c` |
| 15 | AGENTS.md doesn't say enough to use the module | High | `e9ba466`, `06c5a53` |

## How it was reviewed

- Four agents reviewed the module. One of them didn't know about this document or the other reviews, and found most of the same problems.
- Every problem was reproduced with small test programs by at least one of them, except where the text says otherwise.
- The fixes were tried on copies outside of the repo. One copy had the fixes for problems 1 to 8 and 10 to 13 together. All tests in `Test.ps1` passed with it, and so did the checks for each of these fixes, except for long paths, which problem 7 describes. That copy has 334 lines instead of 297.
- The test programs and the copies aren't in the repo.

## Problems

### 1. Programs that read input hang until the timeout

Line 73. The module sets `STARTF_USESTDHANDLES`, but not `hStdInput`. The program then reads from its own invisible console, where nobody can type.

These were all still running when their timeout of 3 to 6 seconds ended:

- `cmd /d /c pause`
- `cmd /d /c "set /p x="`
- `pwsh -NoProfile -Command Read-Host`
- A program that reads one line from its standard input

Fix: use `NUL` as the input. Reading from it ends immediately. With this, all four ended in less than 0.3 seconds.

```csharp
using var input = File.Open("NUL", FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Inheritable);
// In STARTUPINFOW:
hStdInput = input.SafeFileHandle.DangerousGetHandle(),
```

### 2. `WaitForExit()` without a number doesn't wait

Line 261. The parameter of the script method has no default, so PowerShell uses 0. The method then looks once and returns `False` while the program still runs. .NET's `Process.WaitForExit()` waits forever, so that's what callers expect.

Fix: use -1 as the default, which already means forever.

```powershell
param([int] $Milliseconds = -1)
```

### 3. `-ArgumentList $null` passes one empty argument

Line 293. `@($program) + $null` adds an element, which becomes `""` on the command line. This can happen when the caller builds the list with an `if` that returns nothing. An empty list works correctly.

Fix:

```powershell
$commandLine = (@($program) + @($ArgumentList ?? @()) | ForEach-Object { ConvertTo-CommandLineArgument $_ }) -join ' '
```

### 4. A test that timed out can count as passed

There are two causes:

- Lines 37 to 42 of `Test.ps1` don't remember the timeout. They only look at the exit code and the text.
- `Kill()` doesn't change the exit code of a program that has already ended.

So if Blender prints `ALL PASSED` and ends with 0, but something that it started hangs, the test takes 2 minutes and then passes. This was checked with the `Complete-Test` function of `Test.ps1`, a timeout of 1.5 seconds, and a program that leaves another one running.

If the test itself hangs, it does fail, but the message is `FAILED (exit code 1)`. That looks like a normal failure, because `Kill()` also uses 1.

`ExitCode` (line 109) can also mislead in other ways:

- While the program runs, it's 259, which looks like a real exit code. If a caller doesn't store the result of `Start-OnHiddenDesktop`, PowerShell even shows `ExitCode 259`.
- After `Dispose()`, it's empty, without an error. `if ($process.ExitCode) { ... }` then treats a failed program like a successful one.

Fix:

- In `Test.ps1`, treat a timeout as a failure, and say in the output that it was one.
- Make `ExitCode` an `int?` that's empty while the program runs. Throwing an error there doesn't work, because PowerShell hides errors from properties and returns an empty value.
- Keep the exit code when `Dispose()` closes the process. This part wasn't tried.

### 5. Output can be lost without an error

Line 183. The output files are opened with `FileShare.ReadWrite`, so nothing stops a second handle from writing to the same file.

- **Two spellings of one file:** line 71 compares the two paths as text. If they're different spellings of the same file, output and errors overwrite each other. 200 of 400 lines were lost with each of these:
  - `same.txt` and `\\?\C:\...\same.txt`
  - `same.txt` and `\\localhost\C$\...\same.txt`
  - `same.txt` and `same.txt` with a space at the end
  - Two paths to the same file, one of them through a junction
  - Two hard links to the same file
- **Two programs with one file:** a second program with the same output path empties the file, even while the first program still uses it.

Different case and `..` are handled correctly.

Fix: use `FileShare.Read | FileShare.Inheritable`. All of these cases then give a clear error that the file is in use, so the module doesn't have to find out whether two paths are the same file. `Get-Content` still works while the program runs.

There's one more case: the files are emptied before the program starts, so a start that fails also deletes the previous output. With the fix for problem 7, this no longer happens for names that don't exist, because the program is looked up first.

### 6. Arguments to `.cmd` and `.bat` files can run as commands

Line 271. Windows runs batch files with Command Prompt, which reads its command line differently from other programs. The comment promises that programs "get exactly this text", but for batch files:

| Argument | What happened |
| --- | --- |
| `a&ver` | The batch file got `a`, and then `ver` ran |
| `a"&echo INJECTED` | The batch file got `a\`, and then `echo` ran |
| `%OS%` | It was replaced with `Windows_NT` |

Normal arguments work, also with spaces and with a space in the path of the batch file.

Fix: refuse `.cmd` and `.bat` files with a clear error. Correct quoting for Command Prompt is hard to get right, and nothing in the repo needs it.

### 7. Programs aren't looked up only in PATH

Line 290. The comment says that Windows looks for a name without a folder in PATH. According to the [documentation of CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw), it first looks in these places:

1. The folder of `pwsh.exe`
2. The folder that the PowerShell process was started in, which isn't PowerShell's current folder
3. The Windows system folders

With one program in the start folder and another one with the same name in PATH, `Get-Command` found the one in PATH, but the module ran the one in the start folder.

Claude's environment sets `NoDefaultCurrentDirectoryInExePath=1`, which turns off the second place. So the same call can run different programs for an agent and in the user's own terminal.

Windows also only adds `.exe` to a name. So a batch file in PATH isn't found by its name alone, although PowerShell finds it.

Fix: find the program with `Get-Command -CommandType Application`, and pass its full path as the first parameter of `CreateProcessW`.

This doesn't help with long paths. A program with a path of about 360 characters fails with "The system cannot find the file specified.", although it exists and Windows is set up for long paths. It only started when the first parameter began with `\\?\`. A current folder of about 350 characters fails with "The directory name is invalid.", also with `\\?\`.

### 8. Errors at the start don't name the program

Lines 187 and 294. If the program doesn't exist, this is the whole message:

```
Exception calling ".ctor" with "5" argument(s): "The system cannot find the file specified."
```

It could also be about the current folder. For a file that isn't a program, the message is even "%1 is not a valid Win32 application."

Fix: add the program and the folder to the message.

### 9. A changed module can't be reloaded in the same session

Line 15. .NET can't replace a type that's already loaded. If the C# code has changed, `Import-Module -Force` fails:

```
Cannot add type. The type name 'HiddenProcess' already exists.
```

This can happen when `Test.ps1` runs again in the same terminal after an edit, on another branch, or from another worktree.

Fix: catch this and tell the user to open a new PowerShell. Another way is to run the tests in their own `pwsh` process.

Don't skip `Add-Type` when the type already exists. The old C# code would then keep running after an edit, which is worse than the error.

### 10. Starting two programs at the same moment fails

Line 60. This only happens with several threads in one PowerShell, for example with `ForEach-Object -Parallel`. Nothing in the repo does that today.

If two threads create the same desktop at the same moment, `CreateDesktopW` fails for one of them with "Access is denied." This happened in 148 of 300 starts. In a test of only `CreateDesktopW`, it was 300 of 600 calls, and none when the desktop was already open. So it mostly affects the first programs, and it needs exact timing: in another test, 4 threads that weren't synchronized had no failure in 48 starts.

The same test showed two other problems with threads:

- PowerShell's own error mode stayed changed afterwards. Line 84 changes it for the whole process, and two threads can restore it in the wrong order.
- In 2 of 107 rounds, a program still held the output file of the other one, because it had inherited the handle.

Fix: allow only one start at a time. With this, all 300 starts worked, and the other two problems didn't come back. The fix for problem 12 doesn't replace this: without the lock, 150 of 300 starts still failed.

```csharp
static readonly object startLock = new();
// In the constructor:
lock (startLock) Start(desktopName, commandLine, folder, outputPath, errorPath);
```

### 11. With too many processes, nothing gets cleaned up

Line 162. The list of processes has room for 1000. If the program and everything that it started are more than that, `IsOver` throws an error. `Kill()` calls it before it ends anything, and `Dispose()` calls `Kill()` before it closes anything. So both only throw an error, and all processes keep running until PowerShell ends. In `Test.ps1`, the other tests also wouldn't be cleaned up, and the environment variables wouldn't be restored.

That many processes are unlikely, but this is the case where cleaning up matters most. It was tested with room for 3 processes instead of 1000, and with 7 processes. The effect on `Test.ps1` comes from reading the code.

Fix:

- Make the list bigger when `QueryInformationJobObject` fails with `ERROR_MORE_DATA` (234).
- In `Dispose()`, close all handles even if `Kill()` fails. Closing the job then ends the processes.

### 12. Programs inherit files that have nothing to do with them

Line 90. The program inherits every inheritable handle of PowerShell, and not only its output files. A file that was opened this way and then closed in PowerShell couldn't be deleted while the program ran. Most scripts don't open files this way.

Fix: tell Windows exactly what the program gets, with `STARTUPINFOEXW` and `EXTENDED_STARTUPINFO_PRESENT`:

- `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` (`0x20002`) has the handles for input, output and errors. The same handle can't be in the list twice, or `CreateProcessW` fails with "The parameter is incorrect." So if output and errors go to the same file, it must be listed once.
- `PROC_THREAD_ATTRIBUTE_JOB_LIST` (`0x2000D`) has the job. This is for problem 13.

`CREATE_SUSPENDED`, `AssignProcessToJobObject`, `ResumeThread` and `TerminateProcess` are no longer needed then. Together with the fixes for problems 1 and 10, the module gets only 14 lines longer.

### 13. If PowerShell is killed during a start, the program can stay behind

Lines 90 to 98. The program starts suspended, and is then put into the job. If PowerShell is killed in between, the program isn't in the job yet, so nothing ends it. It stays suspended until somebody ends it by hand or the user signs out. It also keeps the handles that it inherited. In the test, that included the output of the command that ran the test, which then waited for it.

The gap is very short, so the test made it 6 seconds longer. Raymond Chen describes [the same problem](https://devblogs.microsoft.com/oldnewthing/20230209-00/?p=107812). Customers had found many abandoned suspended processes on their servers, and this was the suspected cause.

Fix: the job list from problem 12. The program is then in the job from the start. With the same longer gap, it was gone after PowerShell was killed.

### 14. After Ctrl+C, `Test.ps1` reports success

Line 95 of `Test.ps1`. Ctrl+C runs the `finally` block, but nothing after it, so `exit 1` is skipped. `pwsh -File Test.ps1` then ends with 0, and a script or agent that checks the exit code thinks that all tests passed. Every PowerShell script works this way.

Fix: move `if (-not $passed) { exit 1 }` to the end of the `finally` block. This was tried with a short script that ends the same way: with a real Ctrl+C, the exit code was 0 before and 1 afterwards.

### 15. AGENTS.md doesn't say enough to use the module

The section "Programs that open windows" only gives the name of the function and the file. `Get-Help Start-OnHiddenDesktop` doesn't help either, because the description (line 278) has no `.SYNOPSIS`, so it isn't shown. An agent has to read the code to find out that:

- `-OutputPath` and `-ErrorPath` are mandatory. `NUL` works for both.
- The program ends together with this PowerShell. If every tool call is a new `pwsh`, an agent can't start a program in one call and look at it in the next one.
- Each argument is its own element. `-ArgumentList 'a b c'` is one argument here, but three with `Start-Process`.
- `WaitForExit` needs a timeout. It also waits for everything that the program started, and there's no way to wait only for the program itself.
- `Dispose()` belongs in a `finally`. Otherwise, the program keeps running unseen after Ctrl+C, until this PowerShell ends.

There's also no help for looking at the window. The object doesn't have the process ID or the name of the desktop, which is `hidden_` and the ID of PowerShell. An agent that needs to see something could go back to the user's desktop because of that.

Fix: add `.SYNOPSIS` and `.EXAMPLE` to the function, and put this example and the facts from the next section into AGENTS.md or the header. Add the process ID and the name of the desktop to the object.

```powershell
Import-Module .\PowerShell\HiddenDesktop.psm1
$process = Start-OnHiddenDesktop -FilePath $program -ArgumentList 'first', 'second' -OutputPath output.txt -ErrorPath errors.txt
try {
    if (-not $process.WaitForExit(60000)) { throw 'It still runs after a minute.' }
    "Exit code: $($process.ExitCode)"
}
finally { $process.Dispose() }
```

## What hidden windows can and can't do

This was tested with `spin-car` from this repo, which uses Direct3D 12, and with a simple window from Windows Forms. The module doesn't document any of it.

| What | Result |
| --- | --- |
| Drawing with Direct3D 12 | Works |
| Screenshot with `PrintWindow` and `PW_RENDERFULLCONTENT` (2) | Works |
| Screenshot by copying the screen | Fails |
| Keys with `PostMessageW` | Works. `spin-car` ended normally after Escape |
| Keys and mouse with `SendInput` | Fails with "Access is denied" (5) |
| Activation and keyboard focus | The window gets both |
| `GetForegroundWindow` | Returns nothing |
| `SetForegroundWindow` | Fails |
| Clipboard | It's the user's clipboard, in both directions |

- **How to reach the window:** screenshots and keys were sent from a thread that opened the desktop with `OpenDesktopW` and switched to it with `SetThreadDesktop`.
- **Programs that check whether they're in the foreground:** they think that they're in the background. So a game that pauses or ignores input then can't be tested this way.
- **Clipboard:** a test that copies something overwrites what the user copied. The header only says that the user's mouse and keyboard can't get in the way. The change counter of the clipboard was the same on both desktops. The review didn't write to the clipboard.

## Programs that can still open a window on the user's desktop

The header and AGENTS.md list two kinds: programs that only allow one instance, and programs with their own window that start console programs. The second one isn't quite right. According to the [source code of Windows Terminal](https://github.com/microsoft/terminal/blob/main/src/server/IoDispatchers.cpp), Windows can open a terminal whenever a program gets a new, visible console. It doesn't look at the desktop that the program is on. So:

- A console program can also cause it, if it starts another one in a new console, for example with `Start-Process` or `start`.
- A program with a window that's still a console program doesn't cause it in the normal way, because everything that it starts shares its invisible console. Blender is one of those.

There may be more kinds that aren't listed, because Windows or another program starts them, and not the hidden program itself:

- Apps from the Microsoft Store with a window
- Programs that are started through COM

None of this was tested, because it could have opened windows on the user's desktop. Two other kinds are fine:

- **Programs that need administrator rights:** starting one gives the error "The requested operation requires elevation.", and no question on the screen. If a hidden program starts one, Windows may still ask. That wasn't tested.
- **Packaged console programs:** PowerShell from the Microsoft Store ran on the hidden desktop. Some others don't start at all since the fix for problem 13, as described [below](#what-was-fixed).

## Smaller points

These were tested:

- **No tests:** the module has none of its own. Most of the problems above are easy to test without a window.
- **Relative output paths:** if PowerShell's current location is the registry, `out.txt` becomes `HKEY_LOCAL_MACHINE\out.txt` in the start folder, which gives an error. Line 287 handles this for the program's folder, but lines 288 and 289 don't handle it for the output files.
- **Paths like `C:tool.exe`:** the module passes them on as they are, so Windows looks in the start folder and not in PowerShell's current folder. Line 291 should also look for `:`.
- **Null characters:** one in an argument cuts off the rest of the command line without an error.
- **Other runspaces:** in a runspace that hasn't imported the module, `WaitForExit` is the C# method, which Ctrl+C can't interrupt.
- **PowerShell version:** line 42 needs C# 9, which came with PowerShell 7.1. Line 1 also allows 7.0.
- **Crashes:** line 84 also turns off Windows Error Reporting, so a crash only leaves the exit code. There was no entry in the event log for any of the crash tests. That's a reasonable price for not waiting on a message that nobody sees, but the comment should mention it.
- **Programs that change their error mode:** then a crash can open a message after all. With the job limit `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION` (`0x400`), a program that did this still ended immediately.
- **Other window stations:** line 76 always uses `WinSta0`. In another window station, every program ended with `0xC0000142`. Services have their own, and probably SSH sessions too. The full name of the current window station works there. Only the name of the desktop, without a window station, doesn't.
- **Programs that leave the job:** a program that starts another one with `CREATE_BREAKAWAY_FROM_JOB` gets "Access is denied." That's what the module needs, but such a program may not work.
- **Timeouts of the tests:** the 2 minutes of each test only start when `Test.ps1` gets to it, although most tests run at the same time. If all 10 hang, that's 20 minutes. This was seen with two tests and a shorter timeout.
- **Folder of the tests:** if PowerShell is killed while `Test.ps1` runs, its folder `k_games-...` stays in the user's temporary folder. An agent's time limit can cause this.

These come from reading the code, and weren't tested:

- **Unchecked results:** nothing checks whether these worked:
  - `ResumeThread` (line 105). If it fails, the program never starts running, and waiting for it takes until the timeout. The fix for problem 12 removes this call.
  - `TerminateJobObject` (line 136).
  - `Kill()` waits for up to 5 seconds (line 137) and then returns, without saying whether everything has ended.
  - `WaitForSingleObject` (lines 175 and 179). An error counts as "still running".
- **Reused process IDs:** line 169 opens a process by its ID. If it has just ended and Windows has already reused the ID, the module waits for the wrong program. That's very unlikely.

## What works

- **Hidden windows:** all 10 tests in `Test.ps1` passed, with the original module and with the fixed copy. Almost 1200 checks during these runs found no visible Blender window on the user's desktop.
- **Cleaning up:**
  - No file was still open after 199 calls of `WaitForExit` that were timed to be close to the end of a program. The same goes for 223 calls of `Dispose()` while a program was starting others, with 6388 files.
  - `Kill()` lists the processes and then ends them, so it could miss one that starts in between. With an artificial gap of 50 ms there, 2328 files were created after `Dispose()` began, and none was still open afterwards in 110 runs.
  - The desktop was gone within 1 ms after `Dispose()`.
  - PowerShell had 523 open handles before and after 300 starts.
- **End of PowerShell:** the hidden program ended when PowerShell was killed. If PowerShell ends without `Dispose()`, its output also closes immediately, so nothing that reads it has to wait.
- **Garbage collection:** if nobody keeps the object, the program still keeps running after a garbage collection, as the comment on line 37 says.
- **Ctrl+C:** a real Ctrl+C stopped `WaitForExit` immediately, and the program didn't notice it. With only the C# method, PowerShell reacted when the wait was over. So the workaround on line 260 is needed, and works.
- **Arguments:** 14 difficult arguments arrived exactly as they were, for example with quotes, backslashes at the end, tabs, line breaks, or nothing in them.
- **Struct sizes:** the three structs that go to Windows have the right sizes for x64: 104, 24 and 144 bytes.
- **Crashes:** a crash and a missing DLL both ended the program within 50 ms, without a message that waits for a click.

## Not worth doing

These came up, but the review recommends against them:

- **Following processes with a completion port instead of a list:** it's a lot more complicated, and the problem that it would solve never happened in the tests.
- **Asking for fewer rights to the desktop than `GENERIC_ALL`:** `DESKTOP_CREATEWINDOW` alone works, but programs don't get this handle, so nothing would change for them.
- **A window station of its own:** hidden programs would get their own clipboard, and probably no terminals on the user's desktop. `spin-car` ran there, but Windows Forms refused to open a window, because it only does that in the user's window station.

## What was fixed

All 15 problems, and most of the smaller points. A second review checked these fixes, and what it found is included here. [Test-HiddenDesktop.ps1](../PowerShell/Test-HiddenDesktop.ps1) now tests the module without opening a window, and takes about 7 seconds.

These fixes are different from the suggestions above:

- **Looking up programs (problem 7):** the module only looks up names without a folder, with `$ExecutionContext.InvokeCommand.GetCommand`. For paths, it checks itself whether the file exists:
  - With a path like `..\tool.exe`, the cmdlet `Get-Command` started at a folder in PATH and not at the current folder.
  - `GetCommand` takes brackets in a path as a pattern. The first version of the fix used it for paths too, so `odd [1]\a.exe` started `odd 1\a.exe` if both existed.
- **Exit code (problem 4):** `Dispose()` now keeps it.
- **After Ctrl+C (problem 14):** this was also tested with the real `Test.ps1` and a real Ctrl+C. The exit code was 0 before and is 1 now.
- **Window stations:** the module now uses the full name of the current one.

These were tested again with the fixed module:

| Test | Result |
| --- | --- |
| All 10 tests in `Test.ps1` | All passed, in 129 seconds |
| Two threads that start programs at the same moment | 300 of 300 starts worked |
| Files that are still open after `WaitForExit` | 0 in 195 rounds |
| Files that are still open after `Dispose()` | 0 of 6343 files, in 217 runs |
| Open handles before and after 300 starts | 527 and 529, without growing after the first 100 |
| Entries in the event log after a crash of a program that changed its error mode | 2 before, 0 now |
| `Test.ps1` with a limit of 12 seconds, two tests that hang, and one that leaves something running | 40 seconds before, 15 now |
| `spin-car` with a screenshot and a key press | Works |

This is what's left:

- **Some programs from the Microsoft Store:** `winget` and `wt` don't start anymore, with the error "Access is denied." Windows doesn't let them be in the job from the start, which is the fix for problem 13. Eight others could still be started, for example `pwsh`, `python` and `notepad`.
- **Batch files earlier in PATH:** if PATH has `tool.cmd` in one folder and `tool.exe` in a later one, `tool` now gives the error for batch files. PowerShell would also pick the batch file. The full path of the `.exe` works.
- **Long paths:** a program with a path of more than about 260 characters only starts if the caller puts `\\?\` in front of it. Nothing in the repo has one.
- **Folder of the tests:** `k_games-...` still stays in the temporary folder if PowerShell is killed while `Test.ps1` runs.
- **Other runspaces:** without importing the module there, Ctrl+C still can't interrupt `WaitForExit`.
- **Reused process IDs:** nothing changed, because it's very unlikely.
- **Not tested:** everything that could open a window on the user's desktop, as described [above](#programs-that-can-still-open-a-window-on-the-users-desktop).

## Third review, after the merge

This is about commit `71b8b1c` from 2026-12-31, and line numbers are from that commit. All 24 tests of the module and all 10 tests in `Test.ps1` passed with it. The merge itself is right: `HiddenProcess.cs` has all changes from both sides. A reviewer who didn't know the code looked at it too.

Nothing here is fixed yet.

| # | Problem | Priority |
| --- | --- | --- |
| 16 | Importing the module from a second folder fails | High |
| 17 | Pictures of programs that use OpenGL are empty | High |
| 18 | `Save-HiddenWindow` has no test and no description | Medium |
| 19 | Some programs keep running after `Dispose()` | Medium |
| 20 | Failed tests don't show why the test program failed | Low |
| 21 | No test notices if two of the flags are missing | Low |
| 22 | `Save-HiddenWindow` can't handle relative paths in the registry | Low |
| 23 | The help for sending keys is too complicated | Low |
| 24 | Every new hidden desktop slows down the user's own desktop | High |

### 16. Importing the module from a second folder fails

`HiddenDesktop.psm1`, line 21. If the same PowerShell imports the module from two folders, the second import says "HiddenProcess.cs has changed", even if the files are identical. It happens when someone runs `Test.ps1` from two worktrees in the same terminal, for example.

| Version | Second import of identical files |
| --- | --- |
| `2d6e15d`, before all fixes | Works |
| `d0815e8`, before the merge | Works |
| `5dec496`, `main` before the merge | "The type name 'HiddenProcess' already exists" |
| `71b8b1c`, after the merge | "HiddenProcess.cs has changed" |

The reason is `Add-Type -LiteralPath`, which treats the same code in another file as different. With `-TypeDefinition`, only the code matters.

The test "A changed module asks for a new PowerShell" hides this. It copies the module to another folder, and that alone causes the error. It also passes if the copy isn't changed.

Fix, tried in a copy with all tests:

```powershell
Add-Type -TypeDefinition (Get-Content -LiteralPath (Join-Path $PSScriptRoot 'HiddenProcess.cs') -Raw)
```

A code change still gives the message then. Also add a test that imports an unchanged copy. It has to write the file with `Set-Content -NoNewline` or `Copy-Item`, because one more line break at the end already counts as a change.

### 17. Pictures of programs that use OpenGL are empty

`Save-HiddenWindow` saves the title bar and a gray area, without an error. Blender uses OpenGL by default on this machine, so this affects the program that agents use the most here.

| Blender 5.2.6, after 3, 7 and 14 seconds | Picture |
| --- | --- |
| Default, or `--gpu-backend opengl` | Empty |
| `--gpu-backend vulkan` | Right |

`PrintWindow` with the flags 0, 1, 2 and 3 didn't help. The tests of the add-on aren't affected, because Blender takes those screenshots itself.

Fix: say in the help and in AGENTS.md that Blender needs `--gpu-backend vulkan` for pictures, and that a picture of another OpenGL program can be empty.

### 18. `Save-HiddenWindow` has no test and no description

`HiddenDesktop.psm1`, lines 133 to 137. All 24 tests still pass if the function always throws an error, or if the module doesn't export it.

`Get-Help Save-HiddenWindow` only shows the parameters, because the comment has no `.SYNOPSIS`. So agents don't learn that it takes the largest window, that it saves a PNG file, and that they have to wait first.

Fix: add `.SYNOPSIS`, and an example that starts a program, waits, and saves a picture. The reviewer tried a test with a red window from Windows Forms that checks the color in the middle. It passed 3 of 3 times. The comment at the top of `Test-HiddenDesktop.ps1` says that it never opens a window, so that has to change too.

### 19. Some programs keep running after `Dispose()`

The help says that `Kill()` ends everything that the program started, and AGENTS.md says that the program ends together with PowerShell. That's not always true if PowerShell from the Microsoft Store is involved:

| Started program | What it starts | After `Dispose()` |
| --- | --- | --- |
| `cmd` or Windows PowerShell | `pwsh` from the Store | Keeps running |
| `pwsh` from the Store | `cmd` | Keeps running |
| `pwsh` from the Store | `pwsh` from the Store | Ended |
| `cmd` | Windows PowerShell | Ended |

These programs aren't in the job. Their windows stay on the hidden desktop, `Save-HiddenWindow` doesn't find them, and one kept the output file open. It was the same at `2d6e15d`.

There's no known simple fix. The help and AGENTS.md should mention it.

### 20. Failed tests don't show why the test program failed

`Test-HiddenDesktop.ps1`, line 45. `Invoke-Probe` ignores the exit code and the error output, and the folder with both is deleted afterwards. So a failed test often only says "Got '' instead of ...". Fix: if the exit code isn't 0, throw an error with both.

### 21. No test notices if two of the flags are missing

All tests still pass without these:

- **`CREATE_NO_WINDOW`**, which keeps programs out of the user's terminal. The reviewer tried a check with `GetConsoleProcessList`: it returns 1 with the flag, and 2 without it.
- **`JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`**, which ends crashed programs quickly. The reviewer measured 30 to 77 ms with it, and 1.2 to 1.7 seconds without it. A test could require less than a second.

### 22. `Save-HiddenWindow` can't handle relative paths in the registry

`HiddenDesktop.psm1`, line 143. If the current location is `HKCU:\`, a relative path fails with "The directory HKEY_CURRENT_USER ... does not exist". `Start-OnHiddenDesktop` uses the last folder on a drive then. It's only worth fixing if both can share a small function.

### 23. The help for sending keys is too complicated

`HiddenDesktop.psm1`, lines 90 and 91. The help says to switch a new thread to the desktop with `SetThreadDesktop`. That works, but isn't needed: `OpenDesktopW`, `EnumDesktopWindows` and `PostMessageW` are enough. A key that was sent this way arrived.

### 24. Every new hidden desktop slows down the user's own desktop

`HiddenProcess.cs`, lines 70 and 256. Each start creates the desktop, and it disappears again when the program is over. Windows' window manager (`dwm`) keeps something of each desktop that disappeared, until the user signs out. It then needs more time whenever a program redraws its window.

The user noticed this after a night of stress tests, which started thousands of programs. Everything on the screen stuttered, also after all tests had ended. Signing out fixed it:

| `dwm`, for each image in which something was redrawn | Before signing out | After signing out |
| --- | --- | --- |
| Checking what covers what | 1.9 ms | 0.03 ms |
| Whole image | 4.4 ms | 0.34 ms |

The user's monitors run at 240 Hz, which leaves 4.17 ms for each image.

Afterwards, each part of a start was repeated 300 times. The numbers are for checking what covers what, and vary by about 0.02 ms:

| 300 times | Before | After |
| --- | --- | --- |
| A program without a hidden desktop | 0.063 ms | 0.059 ms |
| A program on one hidden desktop that stays open | 0.059 ms | 0.051 ms |
| Creating and closing a hidden desktop, without a program | 0.052 ms | 0.106 ms |
| A program with a new hidden desktop each time | 0.106 ms | 0.149 ms |

At that rate, it took roughly 10,000 desktops to get to 1.9 ms. A normal run of `Test.ps1` only creates about 10. This was measured on Windows 11, build 26300.10251.

Fix, tried in a copy: keep the handle of the desktop in a static field, and never close it. Then each PowerShell only creates one desktop, however many programs it starts. After 800 starts, the memory of `dwm` was the same, and the time was within the variation. All 24 tests passed.

[main.cpp](../experiment/dwm-desktop-leak/main.cpp) is a small C++ app that shows the bug without the module, for example for a report to Microsoft. It creates and closes empty desktops, and moves a small window to measure `dwm`. In the control round, it makes the same calls while the desktop stays open. This is its output, with a `dwm` that already had about 3000 desktops behind it:

| | Memory of `dwm` | Time of `dwm` for each image | Images per second |
| --- | --- | --- | --- |
| Start | 376.7 MB | 1.93 ms | 240 |
| Control | 376.7 MB | 1.95 ms | 239 |
| 1000 desktops | 389.0 MB | 2.59 ms | 240 |
| 2000 desktops | 402.1 MB | 4.86 ms | 193 |
| 3000 desktops | 414.2 MB | 13.45 ms | 95 |
| 4000 desktops | 427.1 MB | 45.32 ms | 35 |
| 5000 desktops | 441.0 MB | 5948.19 ms | 0 |

So moving a window gets slow much earlier than redrawing one, and the time grows faster than the number of desktops.

Until that's fixed, don't run stress tests that start hundreds of programs on hidden desktops.

### Smaller points

- **Minimized windows:** the picture only shows the title bar, with 237x39 pixels.
- **Batch files with a space at the end:** `'.\tool.cmd '` gets past the check for batch files, and runs. There's no realistic case for it.
- **Style:** `HiddenProcess.cs` doesn't follow the rules for braces and `this.` in `.editorconfig`. Nothing in the repo checks that, so the review recommends leaving it.

### What works

- **Pictures:** right for Direct3D 12, Vulkan, Windows Forms, windows of child processes, two windows, and windows with a different DPI awareness. A program that hangs gives an error after 10 seconds.
- **Threads:** 951 starts and ends from two threads had no errors.
- **Open files:** none in 196 rounds of `WaitForExit`, and none of 6539 files in 218 runs of `Dispose()`.
- **Leaks:** the number of handles stayed the same after 300 starts, 100 failed starts and 60 pictures.
- **Windows and pictures:** they don't slow down `dwm`. That was tested with simple windows, `spin-car` and Blender, and with minimized and hanging windows. Only the desktops do, as described in problem 24.
- **Broken copies:** the tests noticed 15 of 17 deliberately broken copies of the code for starting and ending programs. The other two are problem 21.
