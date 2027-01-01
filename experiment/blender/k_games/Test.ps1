#Requires -Version 7

# Installs the add-on into a temporary Blender profile and runs all tests.
# The user's own Blender settings are never touched, and nothing opens on the user's screen.

param(
    [string] $BlenderPath,
    # Skips the tests that need a Blender window, which take the longest.
    [switch] $NoWindow,
    # Where to put screenshots of the window tests.
    [string] $ScreenshotFolder
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$windowOptions = '--no-window-focus', '--enable-event-simulate', '--window-geometry', '80', '80', '1500', '950'

function Start-Test([string] $Name, [string[]] $Options) {
    # Each test gets its own copy of the profile, because Blender can write to it.
    $folder = Join-Path $testFolder ([IO.Path]::GetFileNameWithoutExtension($Name))
    Copy-Item -LiteralPath $profileFolder -Destination (Join-Path $folder 'profile') -Recurse -Force
    $env:BLENDER_USER_RESOURCES = Join-Path $folder 'profile'
    $env:TEMP = $env:TMP = $folder
    $script = Join-Path $PSScriptRoot "tests\$Name"
    # Without the crash handler, a crash ends Blender. With it, Blender waits for a click on a message nobody can see.
    $arguments = $Options + @('--disable-crash-handler', '--python-exit-code', '1', '--python', $script)
    $output = Join-Path $folder 'output.txt'
    $errors = Join-Path $folder 'errors.txt'
    $process = Start-OnHiddenDesktop -FilePath $blender -ArgumentList $arguments -OutputPath $output -ErrorPath $errors
    $started.Add($process)
    @{ Name = $Name; Process = $process; Clock = [Diagnostics.Stopwatch]::StartNew(); Files = $output, $errors }
}

# Waits for a test, shows its output, and returns whether it passed.
function Complete-Test($Run) {
    # The 2 minutes count from the start of the test, so that they don't add up if several tests hang.
    $hasEnded = $Run.Process.WaitForExit([Math]::Max(0, 120000 - $Run.Clock.ElapsedMilliseconds))
    if (-not $hasEnded) { $Run.Process.Kill() }
    $text = ($Run.Files | ForEach-Object { Get-Content -LiteralPath $_ -Raw }) -join "`n"
    # Blender only prints errors that happen while it draws, so the exit code isn't enough.
    # A test can also pass and end, while something that it started still runs.
    $isOk = $hasEnded -and $Run.Process.ExitCode -eq 0 -and $text -match '(?m)^ALL PASSED' -and $text -notmatch 'Traceback'
    $reason = $hasEnded ? "exit code $($Run.Process.ExitCode)" : 'it still ran after 2 minutes'
    Write-Host "== $($Run.Name): $($isOk ? 'passed' : "FAILED ($reason)")" -ForegroundColor ($isOk ? 'Green' : 'Red')
    Write-Host $text.Trim()
    $isOk
}

$variables = 'BLENDER_USER_RESOURCES', 'TEMP', 'TMP', 'K_GAMES_SCREENSHOTS'
$before = @{}
foreach ($name in $variables) { $before[$name] = [Environment]::GetEnvironmentVariable($name) }
$testFolder = Join-Path ([IO.Path]::GetTempPath()) "k_games-$(New-Guid)"
$started = [Collections.Generic.List[IDisposable]]::new()
$passed = $false
try {
    Import-Module (Join-Path $PSScriptRoot 'KGames.psm1') -Force
    Import-Module (Join-Path $PSScriptRoot '..\..\..\tool\HiddenDesktop\HiddenDesktop.psm1') -Force
    $blender = Find-Blender $BlenderPath
    $profileFolder = Join-Path $testFolder 'profile'
    New-Item -ItemType Directory -Path $profileFolder | Out-Null
    if ($ScreenshotFolder) {
        New-Item -ItemType Directory -Path $ScreenshotFolder -Force | Out-Null
        $env:K_GAMES_SCREENSHOTS = (Resolve-Path -LiteralPath $ScreenshotFolder).Path
    }

    $env:BLENDER_USER_RESOURCES = $profileFolder
    $env:TEMP = $env:TMP = $testFolder
    Install-KGames -Blender $blender -PackageFolder $testFolder

    $background = 'test_cells.py', 'test_fills.py', 'test_barriers.py', 'test_layers.py', 'test_vector.py', 'test_track.py',
        'test_export.py'
    $windowed = $NoWindow ? @() : @('test_window.py', 'test_shapes_window.py', 'test_track_window.py')

    # Everything runs at the same time, except that only one test has a window at any moment.
    $runs = @($background | ForEach-Object { Start-Test $_ '--background' })
    $openWindow = $windowed ? (Start-Test $windowed[0] $windowOptions) : $null
    $failed = @($runs | Where-Object { -not (Complete-Test $_) } | ForEach-Object Name)
    foreach ($name in $windowed) {
        if (-not $openWindow) { $openWindow = Start-Test $name $windowOptions }
        if (-not (Complete-Test $openWindow)) { $failed += $name }
        $openWindow = $null
    }
    if ($failed) { throw "Failed: $($failed -join ', ')" }
    $passed = $true
}
catch {
    Write-Host $_.Exception.Message -ForegroundColor Red
}
finally {
    # Ends the tests that still run after an error or Ctrl+C. Otherwise, their folders can't be deleted.
    foreach ($process in $started) { $process.Dispose() }
    # This removes the ones that didn't exist before. SetEnvironmentVariable would keep them without any text.
    foreach ($name in $variables) { Set-Item -LiteralPath "Env:$name" -Value $before[$name] }
    if (Test-Path -LiteralPath $testFolder) { Remove-Item -LiteralPath $testFolder -Recurse -Force }
    # Nothing after this block runs after Ctrl+C, and then the exit code would be 0.
    if (-not $passed) { exit 1 }
}
