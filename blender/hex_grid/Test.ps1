#Requires -Version 7

# Installs the add-on into a temporary Blender profile and runs all tests at the same time.
# The user's own Blender settings are never touched.

param(
    [string] $BlenderPath,
    # The window tests open Blender for about half a minute. Leave the mouse out of that window.
    [switch] $NoWindow,
    # Where to put screenshots of the window tests.
    [string] $ScreenshotFolder
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$variables = 'BLENDER_USER_RESOURCES', 'TEMP', 'TMP', 'HEX_GRID_SCREENSHOTS'
$before = @{}
foreach ($name in $variables) { $before[$name] = [Environment]::GetEnvironmentVariable($name) }
$testFolder = Join-Path ([IO.Path]::GetTempPath()) "hex_grid-$(New-Guid)"
$passed = $false
try {
    Import-Module (Join-Path $PSScriptRoot 'HexGrid.psm1') -Force
    $blender = Find-Blender $BlenderPath
    $profileFolder = Join-Path $testFolder 'profile'
    New-Item -ItemType Directory -Path $profileFolder | Out-Null
    if ($ScreenshotFolder) {
        New-Item -ItemType Directory -Path $ScreenshotFolder -Force | Out-Null
        $env:HEX_GRID_SCREENSHOTS = (Resolve-Path -LiteralPath $ScreenshotFolder).Path
    }

    $env:BLENDER_USER_RESOURCES = $profileFolder
    $env:TEMP = $env:TMP = $testFolder
    Install-HexGrid -Blender $blender -PackageFolder $testFolder

    $window = '--no-window-focus', '--enable-event-simulate', '--window-geometry', '80', '80', '1500', '950'
    $tests = [ordered] @{
        'test_cells.py' = @('--background')
        'test_grid.py' = @('--background')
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
        $arguments = $test.Value + @('--python-exit-code', '1', '--python', "`"$script`"")
        $output = Join-Path $folder 'output.txt'
        $errors = Join-Path $folder 'errors.txt'
        $process = Start-Process -FilePath $blender -ArgumentList $arguments -PassThru -NoNewWindow `
            -RedirectStandardOutput $output -RedirectStandardError $errors
        # Without this, PowerShell doesn't know the exit code later.
        $null = $process.Handle
        @{ Name = $test.Key; Process = $process; Files = $output, $errors }
    }

    $failed = @()
    foreach ($run in $runs) {
        if (-not $run.Process.WaitForExit(120000)) {
            $run.Process.Kill()
            $run.Process.WaitForExit()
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
