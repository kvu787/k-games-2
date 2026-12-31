#Requires -Version 7

# Runs programs on a separate desktop that isn't on the screen, for tests that need a window.
#
# The taskbar doesn't know about windows on other desktops. Opening several Blender windows on the user's own desktop
# has frozen it more than once. The user's mouse and keyboard can't get in the way of the tests there either.
#
# Some programs can still open a window on the user's own desktop:
# - Programs that only allow one instance, if the user already has one open. The new one hands over to that one.
# - Programs that start a console program in a new console, because Windows can open a terminal for it. Most programs with a
#   window always do that, and others do it for example with Start-Process. Blender is fine, because it's a console program.
# - Maybe apps from the Microsoft Store, and programs that are started through COM. Windows starts those itself.
#
# Some programs from the Microsoft Store, such as winget, don't start at all. Windows says "Access is denied.", because it
# doesn't let them be in the job of this module from the start.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

try {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public sealed class HiddenProcess : IDisposable
{
    const uint GENERIC_ALL = 0x10000000;
    const uint CREATE_NO_WINDOW = 0x08000000;
    const uint EXTENDED_STARTUPINFO_PRESENT = 0x80000;
    const int PROC_THREAD_ATTRIBUTE_HANDLE_LIST = 0x20002;
    const int PROC_THREAD_ATTRIBUTE_JOB_LIST = 0x2000D;
    const uint SEM_FAILCRITICALERRORS = 0x1;
    const uint SEM_NOGPFAULTERRORBOX = 0x2;
    const int STARTF_USESTDHANDLES = 0x100;
    const int UOI_NAME = 2;
    const int JobObjectBasicProcessIdList = 3;
    const int JobObjectExtendedLimitInformation = 9;
    const uint JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION = 0x400;
    const uint JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000;
    const uint SYNCHRONIZE = 0x100000;
    const uint WAIT_FAILED = 0xFFFFFFFF;
    const int ERROR_MORE_DATA = 234;

    // Two threads can't create the same desktop at the same moment. They would also mix up their error modes.
    static readonly object startLock = new object();

    // There's no finalizer on purpose. If nobody keeps this object, the program should run until this PowerShell ends,
    // and not until the garbage collector happens to run.
    IntPtr desktop, job, process;
    int? exitCode;

    // Handles of the processes in the job that were still running at the last look, by process ID.
    readonly Dictionary<int, IntPtr> running = new Dictionary<int, IntPtr>();

    // What Windows says about the processes in the job. It starts with two 32-bit numbers: how many processes there are, and how
    // many of them are in this list. Their IDs come after that.
    long[] list = new long[1 + 10];

    public int Id { get; private set; }
    public string Desktop { get; }

    public HiddenProcess(string desktopName, string program, string commandLine, string folder, string outputPath,
        string errorPath)
    {
        Desktop = desktopName;
        try
        {
            lock (startLock) Start(desktopName, program, commandLine, folder, outputPath, errorPath);
        }
        catch
        {
            Dispose();
            throw;
        }
    }

    void Start(string desktopName, string program, string commandLine, string folder, string outputPath, string errorPath)
    {
        // Opens the desktop if it already exists. It disappears when nothing uses it anymore.
        desktop = CreateDesktopW(desktopName, IntPtr.Zero, IntPtr.Zero, 0, GENERIC_ALL, IntPtr.Zero);
        Check(desktop != IntPtr.Zero);

        // Nobody would see a program that stays open there, so it ends together with this PowerShell.
        job = CreateJobObjectW(IntPtr.Zero, null);
        Check(job != IntPtr.Zero);
        var limits = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        {
            LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION,
        };
        Check(SetInformationJobObject(job, JobObjectExtendedLimitInformation, ref limits, Marshal.SizeOf(limits)));

        // Nobody can type anything there. Without this, a program that reads input would wait forever.
        using var input = File.Open("NUL", FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Inheritable);
        using var output = OpenOutput(outputPath);
        // With two handles for the same file, output and errors would overwrite each other.
        var isSameFile = string.Equals(outputPath, errorPath, StringComparison.OrdinalIgnoreCase);
        using var errors = isSameFile ? output : OpenOutput(errorPath);
        var startup = new STARTUPINFOEXW();
        startup.StartupInfo.cb = Marshal.SizeOf<STARTUPINFOEXW>();
        startup.StartupInfo.lpDesktop = GetWindowStation() + "\\" + desktopName;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = input.SafeFileHandle.DangerousGetHandle();
        startup.StartupInfo.hStdOutput = output.SafeFileHandle.DangerousGetHandle();
        startup.StartupInfo.hStdError = errors.SafeFileHandle.DangerousGetHandle();

        // Puts the program into the job from the start, so it can't stay behind if this PowerShell ends at the wrong moment.
        // Also limits what the program inherits to these files. Windows doesn't allow the same one twice in that list.
        var handles = new[] { job, startup.StartupInfo.hStdInput, startup.StartupInfo.hStdOutput, startup.StartupInfo.hStdError };
        var inheritedCount = isSameFile ? 2 : 3;
        // Only finds out the size, which counts as an error.
        var size = IntPtr.Zero;
        InitializeProcThreadAttributeList(IntPtr.Zero, 2, 0, ref size);
        var handleMemory = Marshal.AllocHGlobal(handles.Length * IntPtr.Size);
        var attributes = Marshal.AllocHGlobal(size);
        var hasAttributes = false;
        // The program inherits the error mode. Without this, a crash or a missing DLL can open a message that nobody sees,
        // and the program waits for a click on it. The job does the same for programs that change their error mode. A crash then
        // only leaves its exit code, because this also turns off Windows Error Reporting.
        var errorMode = GetErrorMode();
        SetErrorMode(errorMode | SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        try
        {
            Marshal.Copy(handles, 0, handleMemory, handles.Length);
            hasAttributes = InitializeProcThreadAttributeList(attributes, 2, 0, ref size);
            Check(hasAttributes);
            Check(UpdateProcThreadAttribute(attributes, 0, (IntPtr)PROC_THREAD_ATTRIBUTE_JOB_LIST,
                handleMemory, (IntPtr)IntPtr.Size, IntPtr.Zero, IntPtr.Zero));
            Check(UpdateProcThreadAttribute(attributes, 0, (IntPtr)PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                handleMemory + IntPtr.Size, (IntPtr)(inheritedCount * IntPtr.Size), IntPtr.Zero, IntPtr.Zero));
            startup.lpAttributeList = attributes;

            // CREATE_NO_WINDOW gives a console program its own invisible console. Otherwise, it would read what the user types
            // into this PowerShell's terminal, or Windows could open a terminal for it on the user's desktop.
            Check(CreateProcessW(program, new StringBuilder(commandLine), IntPtr.Zero, IntPtr.Zero, true,
                CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT, IntPtr.Zero, folder, ref startup, out var started));
            process = started.hProcess;
            Id = started.dwProcessId;
            CloseHandle(started.hThread);
        }
        finally
        {
            SetErrorMode(errorMode);
            if (hasAttributes) DeleteProcThreadAttributeList(attributes);
            Marshal.FreeHGlobal(attributes);
            Marshal.FreeHGlobal(handleMemory);
        }
    }

    /// Empty while the program itself still runs. Something that it started can run for longer.
    public int? ExitCode
    {
        get
        {
            if (exitCode == null && process != IntPtr.Zero && HasEnded(process))
            {
                Check(GetExitCodeProcess(process, out var code));
                exitCode = code;
            }
            return exitCode;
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
        if (IsOver()) return;
        Check(TerminateJobObject(job, 1));
        if (!WaitForExit(5000)) throw new TimeoutException("The program still runs 5 seconds after it was ended.");
    }

    /// Ends the program if it still runs. Its files can be deleted afterwards.
    public void Dispose()
    {
        try
        {
            if (process != IntPtr.Zero)
            {
                Kill();
                // Windows forgets it when this closes the process.
                exitCode = ExitCode;
            }
        }
        catch (Exception e) when (e is Win32Exception || e is TimeoutException)
        {
            // Closing the job ends the program too. An error here would only keep the caller from cleaning up the rest.
        }
        foreach (var handle in running.Values) CloseHandle(handle);
        running.Clear();
        if (process != IntPtr.Zero) CloseHandle(process);
        if (job != IntPtr.Zero) CloseHandle(job);
        if (desktop != IntPtr.Zero) CloseDesktop(desktop);
        process = job = desktop = IntPtr.Zero;
    }

    // The job stops listing a process shortly before the files of that process are closed. So this keeps a handle of each one
    // and waits until all of them have really ended.
    bool IsOver()
    {
        if (job == IntPtr.Zero) throw new ObjectDisposedException(nameof(HiddenProcess));

        while (!QueryInformationJobObject(job, JobObjectBasicProcessIdList, list, list.Length * sizeof(long), IntPtr.Zero))
        {
            Check(Marshal.GetLastWin32Error() == ERROR_MORE_DATA);
            list = new long[list.Length * 2];
        }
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
            if (!HasEnded(handle)) continue;
            CloseHandle(handle);
            running.Remove(id);
        }
        return count == 0 && running.Count == 0 && HasEnded(process);
    }

    static bool HasEnded(IntPtr process)
    {
        var result = WaitForSingleObject(process, 0);
        Check(result != WAIT_FAILED);
        return result == 0;
    }

    // Nothing else can write to the file while it's open. Otherwise, a second program would empty it, and so would two different
    // spellings of the same path.
    static FileStream OpenOutput(string path) =>
        File.Open(path, FileMode.Create, FileAccess.Write, FileShare.Read | FileShare.Inheritable);

    // The one where CreateDesktopW creates the desktop. It's usually WinSta0, but services have their own.
    static string GetWindowStation()
    {
        var name = new StringBuilder(256);
        Check(GetUserObjectInformationW(GetProcessWindowStation(), UOI_NAME, name, name.Capacity * sizeof(char), IntPtr.Zero));
        return name.ToString();
    }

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
    struct STARTUPINFOEXW
    {
        public STARTUPINFOW StartupInfo;
        public IntPtr lpAttributeList;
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
    [DllImport("user32.dll")]
    static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32.dll", SetLastError = true)]
    static extern IntPtr GetProcessWindowStation();
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool GetUserObjectInformationW(IntPtr handle, int kind, StringBuilder info, int size, IntPtr neededSize);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcessW(string application, StringBuilder commandLine, IntPtr processSecurity,
        IntPtr threadSecurity, bool inheritHandles, uint flags, IntPtr environment, string folder,
        ref STARTUPINFOEXW startup, out PROCESS_INFORMATION started);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateJobObjectW(IntPtr security, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetInformationJobObject(IntPtr job, int kind, ref JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits, int size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool QueryInformationJobObject(IntPtr job, int kind, [Out] long[] info, int size, IntPtr returnedSize);
    [DllImport("kernel32.dll")]
    static extern IntPtr OpenProcess(uint access, bool inheritHandle, int id);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool InitializeProcThreadAttributeList(IntPtr attributes, int count, int flags, ref IntPtr size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool UpdateProcThreadAttribute(IntPtr attributes, uint flags, IntPtr attribute, IntPtr value, IntPtr size,
        IntPtr previousValue, IntPtr returnedSize);
    [DllImport("kernel32.dll")]
    static extern void DeleteProcThreadAttributeList(IntPtr attributes);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool TerminateJobObject(IntPtr job, uint exitCode);
    [DllImport("kernel32.dll", SetLastError = true)]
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
}
catch {
    if ('HiddenProcess' -as [type]) {
        throw 'HiddenDesktop.psm1 has changed, but .NET cannot replace the code that is already loaded. Open a new PowerShell.'
    }
    throw
}

# The program has its own console, so it doesn't notice when the user presses Ctrl+C. PowerShell only reacts to that between
# two calls, so this waits in short steps.
Update-TypeData -TypeName HiddenProcess -MemberType ScriptMethod -MemberName WaitForExit -Force -Value {
    param([int] $Milliseconds = -1)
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
    <#
    .SYNOPSIS
    Starts a program on a desktop that isn't on the screen.

    .DESCRIPTION
    The program ends together with this PowerShell, because nobody would see it if it stayed open. It can't read any input.

    Everything that the program starts belongs to it. This returns an object with:
    - WaitForExit(milliseconds): returns whether all of it has ended in that time. Without a number, it waits forever.
    - ExitCode: empty while the program itself still runs.
    - Kill(): ends all of it.
    - Dispose(): does that too, and closes everything. The output files can be deleted afterwards. Call it in a finally block.
      Otherwise, the program keeps running after Ctrl+C or an error.
    - Id: the process ID.
    - Desktop: the name of the desktop.

    .PARAMETER FilePath
    The path of a program, or the name of one in PATH. Batch files don't work.

    .PARAMETER ArgumentList
    Every element is one argument, also if it has spaces. Start-Process would split it.

    .PARAMETER OutputPath
    The file for the output. It's replaced if it exists. Use NUL if you don't need the output.

    .PARAMETER ErrorPath
    The same for the errors. It can be the same file.

    .EXAMPLE
    $process = Start-OnHiddenDesktop -FilePath blender -ArgumentList '--python', 'test.py' -OutputPath output.txt -ErrorPath errors.txt
    try {
        if (-not $process.WaitForExit(60000)) { throw 'It still runs after a minute.' }
        "Exit code: $($process.ExitCode)"
    }
    finally { $process.Dispose() }

    .NOTES
    Windows on that desktop draw as usual, also with Direct3D 12. To reach them, open the desktop with OpenDesktopW, and switch
    a new thread to it with SetThreadDesktop. That thread can then use:
    - EnumWindows to find the window.
    - PrintWindow with PW_RENDERFULLCONTENT (2) for a screenshot. Copying the screen doesn't work.
    - PostMessageW to press keys. SendInput doesn't work.

    These are different from windows on the user's desktop:
    - They're never the foreground window, although they get the focus. Some games pause then or ignore their input.
    - They share the clipboard with the user. A program that copies something overwrites what the user copied.
    #>
    param(
        [Parameter(Mandatory)] [string] $FilePath,
        [string[]] $ArgumentList = @(),
        [Parameter(Mandatory)] [string] $OutputPath,
        [Parameter(Mandatory)] [string] $ErrorPath
    )

    # .NET and Windows don't know PowerShell's current folder, so they would look for relative paths somewhere else.
    $folder = (Get-Location -PSProvider FileSystem).ProviderPath
    # The current location can also be something else, such as the registry.
    Push-Location -LiteralPath (Get-Location -PSProvider FileSystem).Path
    try {
        $output = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($OutputPath)
        $errors = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($ErrorPath)
        $path = $FilePath -match '[\\/:]' ? $PSCmdlet.GetUnresolvedProviderPathFromPSPath($FilePath) : $null
    }
    finally { Pop-Location }
    if ($path) {
        $program = $path, "$path.exe" | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
    }
    else {
        # Looks for a name without a folder in PATH. Windows would look in some other folders first. This isn't for paths,
        # because it takes brackets in them as a pattern.
        $command = $ExecutionContext.InvokeCommand.GetCommand($FilePath, 'Application')
        $program = $command ? $command.Source : $null
    }
    if (-not $program) { throw "'$FilePath' doesn't exist, or it isn't a program." }
    # Command Prompt runs these, and it can run a part of an argument as a command.
    if ($program -match '\.(cmd|bat)\z') { throw "'$program' is a batch file. Only programs can run on the hidden desktop." }
    if ("$ArgumentList".Contains("`0")) { throw 'An argument contains a null character, which would cut off the rest.' }

    $commandLine = (@($program) + @($ArgumentList ?? @()) | ForEach-Object { ConvertTo-CommandLineArgument $_ }) -join ' '
    try { return [HiddenProcess]::new("hidden_$PID", $program, $commandLine, $folder, $output, $errors) }
    catch { throw "Can't start '$program' in '$folder': $($_.Exception.GetBaseException().Message)" }
}

Export-ModuleMember -Function Start-OnHiddenDesktop
