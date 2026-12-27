#Requires -Version 7

# Runs programs on a separate desktop that isn't on the screen, for tests that need a window.
#
# The taskbar doesn't know about windows on other desktops. Opening several Blender windows on the user's own desktop
# has frozen it more than once. The user's mouse and keyboard can't get in the way of the tests there either.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

public sealed class HiddenProcess
{
    const uint GENERIC_ALL = 0x10000000;
    const uint CREATE_SUSPENDED = 0x4;
    const uint CREATE_NO_WINDOW = 0x08000000;
    const uint SEM_FAILCRITICALERRORS = 0x1;
    const uint SEM_NOGPFAULTERRORBOX = 0x2;
    const int STARTF_USESTDHANDLES = 0x100;
    const int JobObjectExtendedLimitInformation = 9;
    const uint JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000;

    readonly IntPtr process;
    readonly IntPtr job;

    public HiddenProcess(string desktop, string commandLine, string folder, string outputPath, string errorPath)
    {
        // Opens the desktop if it already exists. It disappears when nothing uses it anymore.
        Check(CreateDesktopW(desktop, IntPtr.Zero, IntPtr.Zero, 0, GENERIC_ALL, IntPtr.Zero) != IntPtr.Zero);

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
            lpDesktop = "WinSta0\\" + desktop,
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

    public bool WaitForExit(int milliseconds) => WaitForSingleObject(process, milliseconds) == 0;

    /// Also ends everything that the program started.
    public void Kill()
    {
        TerminateJobObject(job, 1);
        WaitForExit(5000);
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

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, int flags, uint access, IntPtr security);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcessW(string application, StringBuilder commandLine, IntPtr processSecurity,
        IntPtr threadSecurity, bool inheritHandles, uint flags, IntPtr environment, string folder,
        ref STARTUPINFOW startup, out PROCESS_INFORMATION started);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateJobObjectW(IntPtr security, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetInformationJobObject(IntPtr job, int kind, ref JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits, int size);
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
    <# Starts a program, and returns it with WaitForExit(milliseconds), ExitCode and Kill(). #>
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

Export-ModuleMember -Function Start-OnHiddenDesktop
