// HiddenDesktop.psm1 compiles this.

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

/// A visible window of a hidden program.
public sealed class HiddenWindow
{
    internal IntPtr Handle;
    public string Title { get; internal set; }
    public int Width { get; internal set; }
    public int Height { get; internal set; }

    public override string ToString() => $"{Title} ({Width}x{Height})";
}

public sealed class HiddenPicture
{
    /// Whoever gets this has to delete it with DeleteObject.
    public IntPtr Bitmap { get; internal set; }
    /// Whether everything inside the frame of the window has the same color.
    public bool IsOneColor { get; internal set; }
    /// All visible windows of the program. The picture shows the first one, which is the largest.
    public HiddenWindow[] Windows { get; internal set; }
}

public sealed class HiddenProcess : IDisposable
{
    const uint GENERIC_ALL = 0x10000000;
    const uint CREATE_NO_WINDOW = 0x08000000;
    const uint EXTENDED_STARTUPINFO_PRESENT = 0x80000;
    const int PROC_THREAD_ATTRIBUTE_HANDLE_LIST = 0x20002;
    const int PROC_THREAD_ATTRIBUTE_JOB_LIST = 0x2000D;
    const int PROC_THREAD_ATTRIBUTE_DESKTOP_APP_POLICY = 0x20012;
    const int PROCESS_CREATION_DESKTOP_APP_BREAKAWAY_DISABLE_PROCESS_TREE = 0x2;
    const uint SEM_FAILCRITICALERRORS = 0x1;
    const uint SEM_NOGPFAULTERRORBOX = 0x2;
    const int STARTF_USESTDHANDLES = 0x100;
    const int UOI_NAME = 2;
    const int JobObjectBasicProcessIdList = 3;
    const int JobObjectExtendedLimitInformation = 9;
    const uint JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION = 0x400;
    const uint JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000;
    const uint PW_RENDERFULLCONTENT = 0x2;
    const uint SYNCHRONIZE = 0x100000;
    const uint WAIT_FAILED = 0xFFFFFFFF;
    const int ERROR_MORE_DATA = 234;

    // Two threads can't create the desktop at the same moment. They would also mix up their error modes.
    static readonly object startLock = new object();

    // Stays open until this PowerShell ends. Windows' window manager (dwm) keeps something of each desktop that disappears, and
    // gets slower with it until the user signs out or dwm restarts. After thousands of desktops, everything on the screen
    // stuttered.
    static IntPtr desktop;
    static readonly string desktopName = "hidden_" + Process.GetCurrentProcess().Id;

    // There's no finalizer on purpose. If nobody keeps this object, the program should run until this PowerShell ends,
    // and not until the garbage collector happens to run.
    IntPtr job, process;
    int? exitCode;

    delegate bool EnumWindowsProc(IntPtr window, IntPtr parameter);

    // Handles of the processes in the job that were still running at the last look, by process ID.
    readonly Dictionary<int, IntPtr> running = new Dictionary<int, IntPtr>();

    // What Windows says about the processes in the job. It starts with two 32-bit numbers: how many processes there are, and how
    // many of them are in this list. Their IDs come after that.
    long[] list = new long[1 + 10];

    public int Id { get; private set; }
    public string Desktop => desktopName;

    public HiddenProcess(string program, string commandLine, string folder, string outputPath, string errorPath)
    {
        try
        {
            lock (startLock) Start(program, commandLine, folder, outputPath, errorPath);
        }
        catch
        {
            Dispose();
            throw;
        }
    }

    void Start(string program, string commandLine, string folder, string outputPath, string errorPath)
    {
        if (desktop == IntPtr.Zero)
        {
            desktop = CreateDesktopW(desktopName, IntPtr.Zero, IntPtr.Zero, 0, GENERIC_ALL, IntPtr.Zero);
            Check(desktop != IntPtr.Zero);
        }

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
        InitializeProcThreadAttributeList(IntPtr.Zero, 3, 0, ref size);
        var handleMemory = Marshal.AllocHGlobal(handles.Length * IntPtr.Size);
        var policyMemory = Marshal.AllocHGlobal(sizeof(int));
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
            Marshal.WriteInt32(policyMemory, PROCESS_CREATION_DESKTOP_APP_BREAKAWAY_DISABLE_PROCESS_TREE);
            hasAttributes = InitializeProcThreadAttributeList(attributes, 3, 0, ref size);
            Check(hasAttributes);
            Check(UpdateProcThreadAttribute(attributes, 0, (IntPtr)PROC_THREAD_ATTRIBUTE_JOB_LIST,
                handleMemory, (IntPtr)IntPtr.Size, IntPtr.Zero, IntPtr.Zero));
            Check(UpdateProcThreadAttribute(attributes, 0, (IntPtr)PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                handleMemory + IntPtr.Size, (IntPtr)(inheritedCount * IntPtr.Size), IntPtr.Zero, IntPtr.Zero));
            // Without this, what an app from the Microsoft Store starts would leave the job. PowerShell can be such an app.
            Check(UpdateProcThreadAttribute(attributes, 0, (IntPtr)PROC_THREAD_ATTRIBUTE_DESKTOP_APP_POLICY,
                policyMemory, (IntPtr)sizeof(int), IntPtr.Zero, IntPtr.Zero));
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
            Marshal.FreeHGlobal(policyMemory);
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

    /// Takes a picture of the largest visible window.
    public HiddenPicture CaptureWindow()
    {
        // This also updates the list of running processes.
        if (IsOver()) throw new InvalidOperationException("The program has already ended.");

        HiddenPicture picture = null;
        Exception error = null;
        // The program draws its window itself, so this would wait forever if the program hangs. That's why it has its own
        // thread, which also keeps the DPI awareness of PowerShell's thread as it is.
        var thread = new Thread(() =>
        {
            try
            {
                picture = CaptureWindowOnThisThread();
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
        return picture;
    }

    HiddenPicture CaptureWindowOnThisThread()
    {
        var windows = new List<HiddenWindow>();
        EnumDesktopWindows(desktop, (window, _) =>
        {
            GetWindowThreadProcessId(window, out var id);
            if (!running.ContainsKey(id) || !IsWindowVisible(window)) return true;
            // If the program isn't DPI aware, Windows stretches its window on the screen, but not in the picture. With the
            // same DPI awareness as the window, this gets the size from before that.
            SetThreadDpiAwarenessContext(GetWindowDpiAwarenessContext(window));
            if (!GetWindowRect(window, out var rect)) return true;
            int width = rect.Right - rect.Left, height = rect.Bottom - rect.Top;
            // Windows itself adds some that have no size, for example for administrator prompts.
            if (width == 0 || height == 0) return true;
            var title = new StringBuilder(256);
            GetWindowTextW(window, title, title.Capacity);
            windows.Add(new HiddenWindow { Handle = window, Title = title.ToString(), Width = width, Height = height });
            return true;
        }, IntPtr.Zero);
        if (windows.Count == 0) throw new InvalidOperationException("The program has no visible window.");

        var sorted = windows.OrderByDescending(window => (long)window.Width * window.Height).ToArray();
        var largest = sorted[0];
        SetThreadDpiAwarenessContext(GetWindowDpiAwarenessContext(largest.Handle));
        var bitmap = CreateBitmap(largest.Width, largest.Height, 1, 32, IntPtr.Zero);
        var context = CreateCompatibleDC(IntPtr.Zero);
        var previous = SelectObject(context, bitmap);
        // Don't replace this with BitBlt. That copies the user's own desktop, even though the window isn't there.
        // Without PW_RENDERFULLCONTENT, anything that's drawn with Direct3D would be missing.
        var isOk = PrintWindow(largest.Handle, context, PW_RENDERFULLCONTENT);
        SelectObject(context, previous);
        DeleteDC(context);
        if (isOk) return new HiddenPicture { Bitmap = bitmap, IsOneColor = IsOneColor(largest, bitmap), Windows = sorted };
        DeleteObject(bitmap);
        throw new InvalidOperationException("Windows couldn't capture the window.");
    }

    // Leaves out the frame, because Windows draws that, even if the program draws nothing. Also leaves out the edges inside of it.
    // Windows blends them with the frame if the corners are round, or if the program isn't DPI aware.
    static bool IsOneColor(HiddenWindow window, IntPtr bitmap)
    {
        const int EDGE = 10;
        var pixels = new int[window.Width * window.Height];
        GetBitmapBits(bitmap, pixels.Length * sizeof(int), pixels);
        var origin = new POINT();
        ClientToScreen(window.Handle, ref origin);
        GetWindowRect(window.Handle, out var frame);
        GetClientRect(window.Handle, out var inside);
        int left = origin.X - frame.Left + EDGE, right = origin.X - frame.Left + inside.Right - EDGE;
        int top = origin.Y - frame.Top + EDGE, bottom = origin.Y - frame.Top + inside.Bottom - EDGE;
        // There's almost nothing inside a minimized window. The window can also have a different size by now.
        if (left >= right || top >= bottom || left < 0 || top < 0 || right > window.Width || bottom > window.Height) return false;
        for (var y = top; y < bottom; y++)
        {
            for (var x = left; x < right; x++)
            {
                if (pixels[y * window.Width + x] != pixels[top * window.Width + left]) return false;
            }
        }
        return true;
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
        process = job = IntPtr.Zero;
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

    [StructLayout(LayoutKind.Sequential)]
    struct RECT
    {
        public int Left, Top, Right, Bottom;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct POINT
    {
        public int X, Y;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, int flags, uint access, IntPtr security);
    [DllImport("user32.dll", SetLastError = true)]
    static extern IntPtr GetProcessWindowStation();
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool GetUserObjectInformationW(IntPtr handle, int kind, StringBuilder info, int size, IntPtr neededSize);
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
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetWindowTextW(IntPtr window, StringBuilder text, int size);
    [DllImport("user32.dll")]
    static extern bool GetWindowRect(IntPtr window, out RECT rect);
    [DllImport("user32.dll")]
    static extern bool GetClientRect(IntPtr window, out RECT rect);
    [DllImport("user32.dll")]
    static extern bool ClientToScreen(IntPtr window, ref POINT point);
    [DllImport("user32.dll")]
    static extern bool PrintWindow(IntPtr window, IntPtr context, uint flags);
    [DllImport("gdi32.dll")]
    static extern IntPtr CreateBitmap(int width, int height, uint planes, uint bitsPerPixel, IntPtr bits);
    [DllImport("gdi32.dll")]
    static extern int GetBitmapBits(IntPtr bitmap, int size, [Out] int[] bits);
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
