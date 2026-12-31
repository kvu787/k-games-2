#Requires -Version 7

# Runs programs on a separate desktop that isn't on the screen, for tests that need a window.
#
# The taskbar doesn't know about windows on other desktops. Opening several Blender windows on the user's own desktop
# has frozen it more than once. The user's mouse and keyboard can't get in the way of the tests there either.
#
# Some programs can still open a window on the user's own desktop:
# - Programs that only allow one instance, if the user already has one open. The new one hands over to that one.
# - Programs with their own window that start console programs. Windows can open a terminal for those.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public sealed class HiddenProcess : IDisposable
{
    const uint GENERIC_ALL = 0x10000000;
    const uint CREATE_SUSPENDED = 0x4;
    const uint CREATE_NO_WINDOW = 0x08000000;
    const uint SEM_FAILCRITICALERRORS = 0x1;
    const uint SEM_NOGPFAULTERRORBOX = 0x2;
    const int STARTF_USESTDHANDLES = 0x100;
    const int JobObjectBasicProcessIdList = 3;
    const int JobObjectExtendedLimitInformation = 9;
    const uint JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000;
    const uint PW_RENDERFULLCONTENT = 0x2;
    const uint SYNCHRONIZE = 0x100000;

    // There's no finalizer on purpose. If nobody keeps this object, the program should run until this PowerShell ends,
    // and not until the garbage collector happens to run.
    IntPtr desktop, job, process;

    delegate bool EnumWindowsProc(IntPtr window, IntPtr parameter);

    // Handles of the processes in the job that were still running at the last look, by process ID.
    readonly Dictionary<int, IntPtr> running = new();

    public HiddenProcess(string desktopName, string commandLine, string folder, string outputPath, string errorPath)
    {
        try
        {
            Start(desktopName, commandLine, folder, outputPath, errorPath);
        }
        catch
        {
            Dispose();
            throw;
        }
    }

    void Start(string desktopName, string commandLine, string folder, string outputPath, string errorPath)
    {
        // Opens the desktop if it already exists. It disappears when nothing uses it anymore.
        desktop = CreateDesktopW(desktopName, IntPtr.Zero, IntPtr.Zero, 0, GENERIC_ALL, IntPtr.Zero);
        Check(desktop != IntPtr.Zero);

        // Nobody would see a program that stays open there, so it ends together with this PowerShell.
        job = CreateJobObjectW(IntPtr.Zero, null);
        Check(job != IntPtr.Zero);
        var limits = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION { LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE };
        Check(SetInformationJobObject(job, JobObjectExtendedLimitInformation, ref limits, Marshal.SizeOf(limits)));

        using var output = OpenOutput(outputPath);
        // With two handles for the same file, output and errors would overwrite each other.
        var isSameFile = string.Equals(outputPath, errorPath, StringComparison.OrdinalIgnoreCase);
        using var errors = isSameFile ? output : OpenOutput(errorPath);
        var startup = new STARTUPINFOW
        {
            cb = Marshal.SizeOf<STARTUPINFOW>(),
            lpDesktop = "WinSta0\\" + desktopName,
            dwFlags = STARTF_USESTDHANDLES,
            hStdOutput = output.SafeFileHandle.DangerousGetHandle(),
            hStdError = errors.SafeFileHandle.DangerousGetHandle(),
        };
        // The program inherits the error mode. Without this, a crash or a missing DLL can open a message that nobody sees,
        // and the program waits for a click on it.
        var errorMode = GetErrorMode();
        SetErrorMode(errorMode | SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        PROCESS_INFORMATION started;
        try
        {
            // CREATE_NO_WINDOW gives a console program its own invisible console. Otherwise, it would read what the user types
            // into this PowerShell's terminal, or Windows could open a terminal for it on the user's desktop.
            Check(CreateProcessW(null, new StringBuilder(commandLine), IntPtr.Zero, IntPtr.Zero, true,
                CREATE_SUSPENDED | CREATE_NO_WINDOW, IntPtr.Zero, folder, ref startup, out started));
        }
        finally
        {
            SetErrorMode(errorMode);
        }
        process = started.hProcess;
        if (!AssignProcessToJobObject(job, process))
        {
            var error = new Win32Exception();
            TerminateProcess(process, 1);
            CloseHandle(started.hThread);
            throw error;
        }
        ResumeThread(started.hThread);
        CloseHandle(started.hThread);
    }

    public int ExitCode
    {
        get
        {
            Check(GetExitCodeProcess(process, out var code));
            return code;
        }
    }

    /// Also waits for everything that the program started, because that can still have a window open.
    public bool WaitForExit(int milliseconds)
    {
        var end = milliseconds < 0 ? long.MaxValue : Environment.TickCount64 + milliseconds;
        while (!IsOver())
        {
            var left = end - Environment.TickCount64;
            if (left <= 0) return false;
            Thread.Sleep((int)Math.Min(left, 10));
        }
        return true;
    }

    /// Also ends everything that the program started.
    public void Kill()
    {
        // The job forgets about its processes as soon as it ends them, so this finds them first.
        IsOver();
        TerminateJobObject(job, 1);
        WaitForExit(5000);
    }

    /// Returns a bitmap of the largest visible window. The caller has to delete it with DeleteObject.
    public IntPtr CaptureWindow()
    {
        // This also updates the list of running processes.
        if (IsOver()) throw new InvalidOperationException("The program has already ended.");

        var bitmap = IntPtr.Zero;
        Exception error = null;
        // The program draws its window itself, so this would wait forever if the program hangs. That's why it has its own
        // thread, which also keeps the DPI awareness of PowerShell's thread as it is.
        var thread = new Thread(() =>
        {
            try
            {
                bitmap = CaptureWindowOnThisThread();
            }
            catch (Exception exception)
            {
                error = exception;
            }
        });
        thread.IsBackground = true;
        thread.Start();
        if (!thread.Join(10000)) throw new TimeoutException("The program didn't draw its window within 10 seconds.");
        if (error != null) ExceptionDispatchInfo.Throw(error);
        return bitmap;
    }

    IntPtr CaptureWindowOnThisThread()
    {
        // Programs can have more visible windows than the one you'd expect, such as invisibly small ones for text input.
        IntPtr largest = IntPtr.Zero;
        int width = 0, height = 0;
        EnumDesktopWindows(desktop, (window, _) =>
        {
            GetWindowThreadProcessId(window, out var id);
            if (!running.ContainsKey(id) || !IsWindowVisible(window)) return true;
            // If the program isn't DPI aware, Windows stretches its window on the screen, but not in the picture. With the
            // same DPI awareness as the window, this gets the size from before that.
            SetThreadDpiAwarenessContext(GetWindowDpiAwarenessContext(window));
            if (!GetWindowRect(window, out var rect)) return true;
            int windowWidth = rect.Right - rect.Left, windowHeight = rect.Bottom - rect.Top;
            if ((long)windowWidth * windowHeight <= (long)width * height) return true;
            (largest, width, height) = (window, windowWidth, windowHeight);
            return true;
        }, IntPtr.Zero);
        if (largest == IntPtr.Zero) throw new InvalidOperationException("The program has no visible window.");

        var bitmap = CreateBitmap(width, height, 1, 32, IntPtr.Zero);
        var context = CreateCompatibleDC(IntPtr.Zero);
        var previous = SelectObject(context, bitmap);
        // Don't replace this with BitBlt. That copies the user's own desktop, even though the window isn't there.
        // Without PW_RENDERFULLCONTENT, anything that's drawn with Direct3D would be missing.
        var isOk = PrintWindow(largest, context, PW_RENDERFULLCONTENT);
        SelectObject(context, previous);
        DeleteDC(context);
        if (isOk) return bitmap;
        DeleteObject(bitmap);
        throw new InvalidOperationException("Windows couldn't capture the window.");
    }

    /// Ends the program if it still runs. Its files can be deleted afterwards.
    public void Dispose()
    {
        if (process != IntPtr.Zero)
        {
            Kill();
            CloseHandle(process);
        }
        foreach (var handle in running.Values) CloseHandle(handle);
        running.Clear();
        if (job != IntPtr.Zero) CloseHandle(job);
        if (desktop != IntPtr.Zero) CloseDesktop(desktop);
        process = job = desktop = IntPtr.Zero;
    }

    // The job stops listing a process shortly before the files of that process are closed. So this keeps a handle of each one
    // and waits until all of them have really ended.
    bool IsOver()
    {
        if (job == IntPtr.Zero) throw new ObjectDisposedException(nameof(HiddenProcess));

        // Starts with two 32-bit numbers: how many processes there are, and how many of them are in this list.
        var list = new long[1 + 1000];
        Check(QueryInformationJobObject(job, JobObjectBasicProcessIdList, list, list.Length * sizeof(long), IntPtr.Zero));
        var count = (int)(list[0] >> 32);
        for (var i = 1; i <= count; i++)
        {
            var id = (int)list[i];
            if (running.ContainsKey(id)) continue;
            var handle = OpenProcess(SYNCHRONIZE, false, id);
            if (handle != IntPtr.Zero) running.Add(id, handle);
        }

        foreach (var (id, handle) in running)
        {
            if (WaitForSingleObject(handle, 0) != 0) continue;
            CloseHandle(handle);
            running.Remove(id);
        }
        return count == 0 && running.Count == 0 && WaitForSingleObject(process, 0) == 0;
    }

    static FileStream OpenOutput(string path) =>
        File.Open(path, FileMode.Create, FileAccess.Write, FileShare.ReadWrite | FileShare.Inheritable);

    static void Check(bool isOk)
    {
        if (!isOk) throw new Win32Exception();
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct STARTUPINFOW
    {
        public int cb;
        public string lpReserved, lpDesktop, lpTitle;
        public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
        public short wShowWindow, cbReserved2;
        public IntPtr lpReserved2, hStdInput, hStdOutput, hStdError;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct PROCESS_INFORMATION
    {
        public IntPtr hProcess, hThread;
        public int dwProcessId, dwThreadId;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION
    {
        public long PerProcessUserTimeLimit, PerJobUserTimeLimit;
        public uint LimitFlags;
        public UIntPtr MinimumWorkingSetSize, MaximumWorkingSetSize;
        public uint ActiveProcessLimit;
        public UIntPtr Affinity;
        public uint PriorityClass, SchedulingClass;
        public ulong ReadOperationCount, WriteOperationCount, OtherOperationCount;
        public ulong ReadTransferCount, WriteTransferCount, OtherTransferCount;
        public UIntPtr ProcessMemoryLimit, JobMemoryLimit, PeakProcessMemoryUsed, PeakJobMemoryUsed;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct RECT
    {
        public int Left, Top, Right, Bottom;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, int flags, uint access, IntPtr security);
    [DllImport("user32.dll")]
    static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32.dll")]
    static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")]
    static extern IntPtr GetWindowDpiAwarenessContext(IntPtr window);
    [DllImport("user32.dll")]
    static extern bool EnumDesktopWindows(IntPtr desktop, EnumWindowsProc callback, IntPtr parameter);
    [DllImport("user32.dll")]
    static extern uint GetWindowThreadProcessId(IntPtr window, out int id);
    [DllImport("user32.dll")]
    static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")]
    static extern bool GetWindowRect(IntPtr window, out RECT rect);
    [DllImport("user32.dll")]
    static extern bool PrintWindow(IntPtr window, IntPtr context, uint flags);
    [DllImport("gdi32.dll")]
    static extern IntPtr CreateBitmap(int width, int height, uint planes, uint bitsPerPixel, IntPtr bits);
    [DllImport("gdi32.dll")]
    static extern IntPtr CreateCompatibleDC(IntPtr context);
    [DllImport("gdi32.dll")]
    static extern IntPtr SelectObject(IntPtr context, IntPtr value);
    [DllImport("gdi32.dll")]
    static extern bool DeleteDC(IntPtr context);
    [DllImport("gdi32.dll")]
    public static extern bool DeleteObject(IntPtr value);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcessW(string application, StringBuilder commandLine, IntPtr processSecurity,
        IntPtr threadSecurity, bool inheritHandles, uint flags, IntPtr environment, string folder,
        ref STARTUPINFOW startup, out PROCESS_INFORMATION started);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateJobObjectW(IntPtr security, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetInformationJobObject(IntPtr job, int kind, ref JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits, int size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool QueryInformationJobObject(IntPtr job, int kind, [Out] long[] info, int size, IntPtr returnedSize);
    [DllImport("kernel32.dll")]
    static extern IntPtr OpenProcess(uint access, bool inheritHandle, int id);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll")]
    static extern bool TerminateJobObject(IntPtr job, uint exitCode);
    [DllImport("kernel32.dll")]
    static extern bool TerminateProcess(IntPtr process, uint exitCode);
    [DllImport("kernel32.dll")]
    static extern uint ResumeThread(IntPtr thread);
    [DllImport("kernel32.dll")]
    static extern uint WaitForSingleObject(IntPtr handle, int milliseconds);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetExitCodeProcess(IntPtr process, out int exitCode);
    [DllImport("kernel32.dll")]
    static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")]
    static extern uint GetErrorMode();
    [DllImport("kernel32.dll")]
    static extern uint SetErrorMode(uint mode);
}
'@
Add-Type -AssemblyName System.Drawing.Common

# The program has its own console, so it doesn't notice when the user presses Ctrl+C. PowerShell only reacts to that between
# two calls, so this waits in short steps.
Update-TypeData -TypeName HiddenProcess -MemberType ScriptMethod -MemberName WaitForExit -Force -Value {
    param([int] $Milliseconds)
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while (-not $this.psbase.WaitForExit(0)) {
        if ($Milliseconds -ge 0 -and $watch.ElapsedMilliseconds -ge $Milliseconds) { return $false }
        Start-Sleep -Milliseconds 10
    }
    $true
}

# Quotes an argument the way programs usually read their command line, so that they get exactly this text.
function ConvertTo-CommandLineArgument([string] $Text) {
    if ($Text -and $Text -notmatch '[\s"]') { return $Text }
    # Backslashes are only special in front of a quote, where each one has to be doubled.
    '"' + ($Text -replace '(\\*)"', '$1$1\"' -replace '(\\+)\z', '$1$1') + '"'
}

function Start-OnHiddenDesktop {
    <# Starts a program, and returns it with WaitForExit(milliseconds), ExitCode, Kill() and Dispose(). #>
    param(
        [Parameter(Mandatory)] [string] $FilePath,
        [string[]] $ArgumentList = @(),
        [Parameter(Mandatory)] [string] $OutputPath,
        [Parameter(Mandatory)] [string] $ErrorPath
    )

    # .NET and Windows don't know PowerShell's current folder, so they would look for relative paths somewhere else.
    $folder = (Get-Location -PSProvider FileSystem).ProviderPath
    $output = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($OutputPath)
    $errors = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($ErrorPath)
    # A name without a folder stays as it is, so that Windows looks for it in PATH.
    $program = $FilePath -match '[\\/]' ? $PSCmdlet.GetUnresolvedProviderPathFromPSPath($FilePath) : $FilePath

    $commandLine = (@($program) + $ArgumentList | ForEach-Object { ConvertTo-CommandLineArgument $_ }) -join ' '
    return [HiddenProcess]::new("hidden_$PID", $commandLine, $folder, $output, $errors)
}

function Save-HiddenWindow {
    <#
    Saves a picture of what a program from Start-OnHiddenDesktop shows in its largest window, as a PNG file. The program
    needs some time to open that window and to draw in it, so wait before you use this.
    #>
    param(
        [Parameter(Mandatory)] [HiddenProcess] $Process,
        [Parameter(Mandatory)] [string] $Path
    )

    $file = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($Path)
    $bitmap = $Process.CaptureWindow()
    try {
        $picture = [Drawing.Image]::FromHbitmap($bitmap)
    } finally {
        [void] [HiddenProcess]::DeleteObject($bitmap)
    }
    try {
        $picture.Save($file, [Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $picture.Dispose()
    }
}

Export-ModuleMember -Function Start-OnHiddenDesktop, Save-HiddenWindow
