# Records the frame times of cpp-spinning-car-test with PresentMon.
#
# Starts the app three times. Each time, it makes one recording of each condition:
#
#   moving   The app is on top of the other windows, and the car is moving.
#   still    The app is on top of the other windows, and the car is held still.
#   covered  The app is beneath the other windows, and the car is moving.
#
# This takes about a minute. The app covers the screen for part of that time, but it never
# takes keyboard focus.
#
# The recordings are saved as MyLogOutput\<date and time>\<condition>-<run>.csv, with one row
# per frame. The average frame rate is 1000 divided by the average of MsBetweenPresents.

param(
    [string] $ApplicationPath = (Join-Path $PSScriptRoot 'MyBuildOutput\Release\cpp-spinning-car-test.exe'),
    [int] $SecondsPerRecording = 4
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$presentMonPath = Join-Path $env:UserProfile 'Program\PresentMon-2.6.1-x64.exe'
$outputFolder = Join-Path $PSScriptRoot ('MyLogOutput\' + (Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'))

# One row per run. Each condition goes first, second and third once, so that the order
# can't favor any of them.
$conditionOrders = @(
    @('covered', 'moving', 'still'),
    @('still', 'covered', 'moving'),
    @('moving', 'still', 'covered')
)

# Controls the app's window through the Windows API, without giving it keyboard focus.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class AppWindow
{
    const uint WM_CLOSE = 0x0010;
    const uint WM_KEYDOWN = 0x0100;

    const uint SWP_NOSIZE = 0x0001;
    const uint SWP_NOMOVE = 0x0002;
    const uint SWP_NOACTIVATE = 0x0010;
    const uint SWP_SHOWWINDOW = 0x0040;

    static readonly IntPtr HWND_BOTTOM = new IntPtr(1);
    static readonly IntPtr HWND_TOPMOST = new IntPtr(-1);

    static IntPtr Window { get { return FindWindowW("CppSpinningCarTestWindow", null); } }

    public static bool Exists() { return Window != IntPtr.Zero; }
    public static bool HasFocus() { return Exists() && GetForegroundWindow() == Window; }

    public static void ShowOnTop() { Show(HWND_TOPMOST); }
    public static void ShowBeneathOtherWindows() { Show(HWND_BOTTOM); }

    // The S key switches between a moving and a stationary car. The title says which it is.
    public static void PressS() { PostMessageW(Window, WM_KEYDOWN, new IntPtr('S'), IntPtr.Zero); }

    public static bool IsCarStationary()
    {
        var title = new StringBuilder(512);
        GetWindowTextW(Window, title, title.Capacity);
        return title.ToString().Contains("Car: Stationary");
    }

    public static void Close() { PostMessageW(Window, WM_CLOSE, IntPtr.Zero, IntPtr.Zero); }

    static void Show(IntPtr position)
    {
        SetWindowPos(Window, position, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }

    [DllImport("user32", CharSet = CharSet.Unicode)]
    static extern IntPtr FindWindowW(string className, string title);

    [DllImport("user32", CharSet = CharSet.Unicode)]
    static extern int GetWindowTextW(IntPtr window, StringBuilder text, int maxLength);

    [DllImport("user32")]
    static extern IntPtr GetForegroundWindow();

    [DllImport("user32")]
    static extern bool PostMessageW(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);

    [DllImport("user32")]
    static extern bool SetWindowPos(IntPtr window, IntPtr insertAfter, int x, int y, int width, int height, uint flags);
}
'@

function Start-App {
    $previousLogDirectory = $env:CPP_SPINNING_CAR_TEST_LOG_DIRECTORY
    try {
        $env:CPP_SPINNING_CAR_TEST_LOG_DIRECTORY = $outputFolder
        # Start it hidden, because a normal start would give it keyboard focus.
        return Start-Process -FilePath $ApplicationPath `
            -WorkingDirectory (Split-Path $ApplicationPath) -WindowStyle Hidden -PassThru
    }
    finally {
        $env:CPP_SPINNING_CAR_TEST_LOG_DIRECTORY = $previousLogDirectory
    }
}

function Wait-AppWindow {
    $stopwatch = [Diagnostics.Stopwatch]::StartNew()
    while (-not [AppWindow]::Exists()) {
        if ($stopwatch.Elapsed.TotalSeconds -gt 15) {
            throw 'The app did not open its window.'
        }
        Start-Sleep -Milliseconds 50
    }
    # Give the app time to finish starting.
    Start-Sleep -Milliseconds 500
}

function Set-Condition {
    param([string] $Condition)

    $carShouldBeStationary = $Condition -eq 'still'
    if ([AppWindow]::IsCarStationary() -ne $carShouldBeStationary) {
        [AppWindow]::PressS()
    }

    if ($Condition -eq 'covered') {
        [AppWindow]::ShowBeneathOtherWindows()
    }
    else {
        [AppWindow]::ShowOnTop()
    }

    # Let the frame rate settle before recording.
    Start-Sleep -Milliseconds 900

    if ([AppWindow]::IsCarStationary() -ne $carShouldBeStationary) {
        throw "The app did not switch to the '$Condition' condition."
    }
}

function Save-Recording {
    param(
        [Diagnostics.Process] $App,
        [string] $Name,
        [switch] $ShowGpuState
    )

    $presentMonLog = Join-Path $outputFolder "$Name.PresentMon.log"
    $presentMonArguments = @(
        '--process_id', $App.Id
        '--output_file', "`"$outputFolder\$Name.csv`""
        '--timed', $SecondsPerRecording
        '--terminate_after_timed'
        '--session_name', 'CppSpinningCarTest'
        # The default is 2048, which could lose frames at thousands of frames per second.
        '--set_circular_buffer_size', 65536
        '--no_console_stats'
    )
    $presentMon = Start-Process -FilePath $presentMonPath -ArgumentList $presentMonArguments `
        -WindowStyle Hidden -RedirectStandardError $presentMonLog -PassThru
    # Without this, PowerShell can't read the exit code later.
    $null = $presentMon.Handle

    if ($ShowGpuState) {
        # Halfway through the recording.
        Start-Sleep -Milliseconds ($SecondsPerRecording * 500)
        $gpuState = nvidia-smi --query-gpu=pstate,clocks.gr,power.draw,temperature.gpu,utilization.gpu --format=csv,noheader
        Write-Host "  GPU performance state, clock, power, temperature and use: $gpuState"
    }

    $timeoutSeconds = $SecondsPerRecording + 15
    if (-not $presentMon.WaitForExit($timeoutSeconds * 1000)) {
        $presentMon.Kill()
        throw "PresentMon did not finish within $timeoutSeconds seconds."
    }
    if ($presentMon.ExitCode -ne 0) {
        throw "PresentMon exited with code $($presentMon.ExitCode). See '$presentMonLog'."
    }
}

function Stop-App {
    param([Diagnostics.Process] $App)

    if ([AppWindow]::Exists()) {
        [AppWindow]::Close()
    }
    if (-not $App.WaitForExit(5000)) {
        $App.Kill()
        Write-Warning 'The app did not close by itself, so it was stopped.'
    }
    elseif ($App.ExitCode -ne 0) {
        Write-Warning "The app exited with code $($App.ExitCode)."
    }
}

if (-not (Test-Path -LiteralPath $ApplicationPath -PathType Leaf)) {
    throw "The app was not found at '$ApplicationPath'. Run Build.cmd first."
}
if (-not (Test-Path -LiteralPath $presentMonPath -PathType Leaf)) {
    throw "PresentMon was not found at '$presentMonPath'."
}
if ([AppWindow]::Exists()) {
    throw 'cpp-spinning-car-test is already running. Close it first, because it would affect the measurements.'
}

$ApplicationPath = Convert-Path -LiteralPath $ApplicationPath
New-Item -ItemType Directory -Path $outputFolder | Out-Null

foreach ($run in 1..$conditionOrders.Count) {
    $app = Start-App
    try {
        Wait-AppWindow
        foreach ($condition in $conditionOrders[$run - 1]) {
            Write-Host "Run ${run}: $condition"
            Set-Condition $condition
            # Reading the GPU's state could disturb the app, so only do it in the last run.
            Save-Recording -App $app -Name "$condition-$run" -ShowGpuState:($run -eq $conditionOrders.Count)
            if ([AppWindow]::HasFocus()) {
                Write-Warning 'The app had keyboard focus, which could affect the measurements.'
            }
        }
    }
    finally {
        Stop-App $app
    }
}

Write-Host "Recordings: $outputFolder"
