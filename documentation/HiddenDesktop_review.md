# Review of HiddenDesktop.psm1

This is a review of [HiddenDesktop.psm1](../PowerShell/HiddenDesktop.psm1) from 2026-12-31, at commit `2d6e15d`. It also covers how [Test.ps1](../experiment/blender/k_games/Test.ps1) uses the module, because nothing else in the repo does. Line numbers are from that commit. Nothing was fixed as part of the review.

The module does its main job: programs open on the hidden desktop, and they're cleaned up afterwards. There are thirteen problems. The first two can easily catch out a caller.

Two other agents reviewed the module separately. The points from their reviews which are included here were tested first, or say that they weren't.

| # | Problem | Fix |
| --- | --- | --- |
| 1 | Programs that read input hang until the timeout | Tried, works |
| 2 | `WaitForExit()` without a number doesn't wait | Tried, works |
| 3 | `-ArgumentList $null` passes one empty argument | Tried, works |
| 4 | A test that timed out can count as passed | Not tried |
| 5 | Output can be lost without an error | Tried, works |
| 6 | Arguments to `.cmd` and `.bat` files can run as commands | Not tried |
| 7 | Programs aren't looked up only in PATH | Not tried |
| 8 | Errors at the start don't name the program | Partly tried |
| 9 | A changed module can't be reloaded in the same session | Not tried |
| 10 | Starting two programs at the same moment fails | Tried, works |
| 11 | With too many processes, nothing gets cleaned up | Partly tried |
| 12 | Programs inherit files that have nothing to do with them | Tried, works |
| 13 | If PowerShell is killed during a start, the program can stay behind | Tried, works |

All thirteen problems were reproduced with small test programs, except where the text says otherwise. The fixes were tried on a copy of the module outside of the repo. The test programs and that copy aren't in the repo.

## Fix first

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

Line 261. The parameter of the script method has no default, so PowerShell uses 0. The method then looks once and returns `False` while the program still runs. .NET's `Process.WaitForExit()` waits forever, so that's what callers expect. `ExitCode` is 259 at that point, see problem 4.

Fix: use -1 as the default, which already means forever.

```powershell
param([int] $Milliseconds = -1)
```

## Worth fixing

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

So if Blender prints `ALL PASSED` and ends with 0, but something that it started hangs, the test takes 2 minutes and then passes. This was checked with the `Complete-Test` function of `Test.ps1`, a timeout of 1.5 seconds, and a program that leaves another one running. The test was reported as passed.

`ExitCode` (line 109) can also mislead in other ways:

- While the program runs, it's 259, which looks like a real exit code.
- After `Dispose()`, it's empty, without an error.

Fix:

- In `Test.ps1`, treat a timeout as a failure, and say in the output that it was one.
- Make `ExitCode` an `int?` that's empty while the program runs. Throwing an error there doesn't work, because PowerShell hides errors from properties and returns an empty value. That was checked too.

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

The path of the program also can't be longer than 260 characters. A program with a path of 359 characters gave "The system cannot find the file specified.", although it existed. This is a documented limit when the program is only part of the command line.

Fix: find the program with `Get-Command -CommandType Application`, and pass its full path as the first parameter of `CreateProcessW`.

### 8. Errors at the start don't name the program

Lines 187 and 294. If the program doesn't exist, this is the whole message:

```
Exception calling ".ctor" with "5" argument(s): "The system cannot find the file specified."
```

It could also be about the current folder or an output file.

Fix: add the path of the program to the message. It also helps to name the Windows function that failed. `Check` can do that with `CallerArgumentExpression`, which worked on a copy.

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

If two threads create the same desktop at the same moment, `CreateDesktopW` fails for one of them with "Access is denied." This happened in 148 of 300 starts. In a test of only `CreateDesktopW`, it was 300 of 600 calls, and none when the desktop was already open. So it mostly affects the first programs.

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

- In `Dispose()`, close all handles even if `Kill()` fails. Closing the job then ends the processes. This was tried and works.
- In `Kill()`, end the job even if the list can't be read. This wasn't tried.
- Make the list bigger when it's too small. This wasn't tried.

### 12. Programs inherit files that have nothing to do with them

Line 90. The program inherits every inheritable handle of PowerShell, and not only its output files. A file that was opened this way and then closed in PowerShell couldn't be deleted while the program ran. Most scripts don't open files this way.

Fix: tell Windows exactly what the program gets, with `STARTUPINFOEXW` and `EXTENDED_STARTUPINFO_PRESENT`:

- `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` (`0x20002`) has the handles for input, output and errors. The same handle can't be in the list twice, or `CreateProcessW` fails with "The parameter is incorrect." So if output and errors go to the same file, it must be listed once.
- `PROC_THREAD_ATTRIBUTE_JOB_LIST` (`0x2000D`) has the job. This is for problem 13.

`CREATE_SUSPENDED`, `AssignProcessToJobObject`, `ResumeThread` and `TerminateProcess` are no longer needed then. Together with the fixes for problems 1 and 10, the module gets only 14 lines longer. In a copy with these changes, the file could be deleted, and these still worked: the hidden desktop, input, output and errors in one file, a crash, and ending a program that had started another one.

### 13. If PowerShell is killed during a start, the program can stay behind

Lines 90 to 98. The program starts suspended, and is then put into the job. If PowerShell is killed in between, the program isn't in the job yet, so nothing ends it. It stays suspended until somebody ends it by hand or the user signs out. It also keeps the handles that it inherited. In the test, that included the output of the command that ran the test, which then waited for it.

The gap is very short, so the test made it 6 seconds longer. Raymond Chen describes [the same problem](https://devblogs.microsoft.com/oldnewthing/20230209-00/?p=107812). Customers had found many abandoned suspended processes on their servers, and this was the suspected cause.

Fix: the job list from problem 12. The program is then in the job from the start. With the same longer gap, it was gone after PowerShell was killed.

## Smaller points

- **No tests:** the module has none of its own. Most of the problems above would be easy to test.
- **Help:** `Get-Help Start-OnHiddenDesktop` doesn't show the description, because it has no `.SYNOPSIS`. The description also leaves out two important things:
  - The program ends together with this PowerShell. For an agent, that can be the end of a single tool call.
  - Callers should call `Dispose()` in a `finally`. Otherwise, the program keeps running unseen after Ctrl+C, until this PowerShell ends.
- **Clipboard:** hidden programs share the user's clipboard. The header only says that the mouse and keyboard can't get in the way. The clipboard's change counter was the same on both desktops. The review didn't write to the clipboard.
- **Relative output paths:** if PowerShell's current location is the registry, `out.txt` becomes `HKEY_LOCAL_MACHINE\out.txt` in the start folder, which gives an error. Line 287 handles this for the program's folder, but lines 288 and 289 don't handle it for the output files.
- **Paths like `C:tool.exe`:** the module passes them on as they are, so Windows looks in the start folder and not in PowerShell's current folder. Line 291 should also look for `:`.
- **Null characters:** one in an argument cuts off the rest of the command line without an error.
- **Other runspaces:** in a runspace that hasn't imported the module, `WaitForExit` is the C# method, which Ctrl+C can't interrupt.
- **PowerShell version:** line 42 needs C# 9, which came with PowerShell 7.1. Line 1 also allows 7.0.

These come from the documentation or from reading the code, and weren't tested:

- **Crash dumps:** according to the [documentation of SetErrorMode](https://learn.microsoft.com/en-us/windows/win32/api/errhandlingapi/nf-errhandlingapi-seterrormode), `SEM_NOGPFAULTERRORBOX` (line 84) turns off Windows Error Reporting. So crashes probably don't leave a dump. That's a reasonable price for not waiting on a message that nobody sees, but the comment should mention it.
- **Error mode of other processes:** a program can change its error mode, and then a crash can open a message after all. With `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`, Windows forces the setting for crashes on every process in the job.
- **Unchecked results:** nothing checks whether these worked:
  - `ResumeThread` (line 105). If it fails, the program never starts running, and waiting for it takes until the timeout. The fix for problem 12 removes this call.
  - `TerminateJobObject` (line 136).
  - `Kill()` waits for up to 5 seconds (line 137) and then returns, without saying whether everything has ended.
  - `WaitForSingleObject` (lines 175 and 179). An error counts as "still running".
- **Other window stations:** line 76 always uses `WinSta0`. That's probably wrong in a service or an SSH session.

## What works

- **Hidden windows:** all 10 tests in `Test.ps1` passed. During the run, 600 checks found no visible Blender window on the user's desktop.
- **Closed files:** no file was still open after 199 calls of `WaitForExit` that were timed to be close to the end of a program. The same goes for 223 calls of `Dispose()` while a program was starting others, with 6388 files.
- **Files of late processes:** `Kill()` lists the processes and then ends them, so it could miss one that starts in between. With an artificial gap of 50 ms there, 2328 files were created after `Dispose()` began, and none was still open afterwards in 110 runs.
- **End of PowerShell:** the hidden program ended when PowerShell was killed. If PowerShell ends without `Dispose()`, its output also closes immediately, so nothing that reads it has to wait.
- **Garbage collection:** if nobody keeps the object, the program still keeps running after a garbage collection, as the comment on line 37 says.
- **Interrupting:** stopping `WaitForExit` took 19 ms. It was stopped from code, and not with a real Ctrl+C.
- **Arguments:** 14 difficult arguments arrived exactly as they were, for example with quotes, backslashes at the end, tabs, line breaks, or nothing in them.
- **Struct sizes:** the three structs that go to Windows have the right sizes for x64: 104, 24 and 144 bytes.
- **Crashes:** a crash and a missing DLL both ended the program within 50 ms, without a message that waits for a click.

## Not tested

The header lists two kinds of programs that can still open a window on the user's own desktop:

- Programs that only allow one instance
- Programs with their own window that start console programs

There may be more that the header doesn't list, because Windows or another program starts them, and not the hidden program itself:

- Apps from the Microsoft Store and other packaged apps
- Programs that are started through COM
- Programs that ask for administrator rights

Testing any of these could have opened windows there, so the review didn't.

## Not worth doing

These came up, but the review recommends against them:

- **Following processes with a completion port instead of a list:** it's a lot more complicated, and the problem that it would solve never happened in the tests.
- **Asking for fewer rights to the desktop than `GENERIC_ALL`:** `DESKTOP_CREATEWINDOW` alone works, but programs don't get this handle, so nothing would change for them.

## Suggested order

Each step can be its own commit or a few of them, with tests for what it fixes:

1. **Starting a program:** problems 1, 5, 7, 8, 10, 12 and 13. They all change the same few lines.
2. **Waiting and cleaning up:** problems 2, 4 and 11, and the unchecked results.
3. **The rest:** problems 3, 6 and 9, the help, and the header.
