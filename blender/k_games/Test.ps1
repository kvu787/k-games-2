#Requires -Version 7

# Installs the add-on into a temporary Blender profile and runs all tests at the same time.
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

$variables = 'BLENDER_USER_RESOURCES', 'TEMP', 'TMP', 'K_GAMES_SCREENSHOTS'
$before = @{}
foreach ($name in $variables) { $before[$name] = [Environment]::GetEnvironmentVariable($name) }
$testFolder = Join-Path ([IO.Path]::GetTempPath()) "k_games-$(New-Guid)"
$passed = $false
try {
    Import-Module (Join-Path $PSScriptRoot 'KGames.psm1') -Force
    Import-Module (Join-Path $PSScriptRoot '..\HiddenDesktop.psm1') -Force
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

    $window = '--no-window-focus', '--enable-event-simulate', '--window-geometry', '80', '80', '1500', '950'
    $tests = [ordered] @{
        'test_cells.py' = @('--background')
        'test_fills.py' = @('--background')
        'test_layers.py' = @('--background')
        'test_export.py' = @('--background')
    }
    if (-not $NoWindow) { $tests['test_window.py'] = $window }

    $runs = foreach ($test in $tests.GetEnumerator()) {
        # Each test gets its own copy of the profile, because Blender can write to it.
        $folder = Join-Path $testFolder ([IO.Path]::GetFileNameWithoutExtension($test.Key))
        Copy-Item -LiteralPath $profileFolder -Destination (Join-Path $folder 'profile') -Recurse -Force
        $env:BLENDER_USER_RESOURCES = Join-Path $folder 'profile'
        $env:TEMP = $env:TMP = $folder
        $script = Join-Path $PSScriptRoot "tests\$($test.Key)"
        # Without the crash handler, a crash ends Blender. With it, Blender waits for a click on a message nobody can see.
        $arguments = $test.Value + @('--disable-crash-handler', '--python-exit-code', '1', '--python', $script)
        $output = Join-Path $folder 'output.txt'
        $errors = Join-Path $folder 'errors.txt'
        $process = Start-OnHiddenDesktop -FilePath $blender -ArgumentList $arguments -OutputPath $output -ErrorPath $errors
        @{ Name = $test.Key; Process = $process; Files = $output, $errors }
    }

    $failed = @()
    foreach ($run in $runs) {
        if (-not $run.Process.WaitForExit(120000)) {
            $run.Process.Kill()
        }
        $text = ($run.Files | ForEach-Object { Get-Content -LiteralPath $_ -Raw }) -join "`n"
        # Blender only prints errors that happen while it draws, so the exit code isn't enough.
        $isOk = $run.Process.ExitCode -eq 0 -and $text -match '(?m)^ALL PASSED' -and $text -notmatch 'Traceback'
        if (-not $isOk) { $failed += $run.Name }
        Write-Host "== $($run.Name): $($isOk ? 'passed' : "FAILED (exit code $($run.Process.ExitCode))")" `
            -ForegroundColor ($isOk ? 'Green' : 'Red')
        Write-Host $text.Trim()
    }
    if ($failed) { throw "Failed: $($failed -join ', ')" }
    $passed = $true
}
catch {
    Write-Host $_.Exception.Message -ForegroundColor Red
}
finally {
    foreach ($name in $variables) { [Environment]::SetEnvironmentVariable($name, $before[$name]) }
    if (Test-Path -LiteralPath $testFolder) { Remove-Item -LiteralPath $testFolder -Recurse -Force }
}
if (-not $passed) { exit 1 }
