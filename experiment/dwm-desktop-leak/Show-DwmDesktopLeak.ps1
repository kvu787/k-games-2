#Requires -Version 7

<#
.SYNOPSIS
Shows a bug in Windows: every desktop that is created and closed again slows down the window manager (dwm.exe).

.DESCRIPTION
Builds main.cpp with Visual Studio, and runs it. That's where everything interesting happens.

It creates and closes thousands of empty desktops. After each round, it moves a small window for a few seconds and measures:
- dwm memory: the private memory of dwm.exe. dwm can also free some for other reasons, so this can go down in between.
- dwm / image: how much processor time dwm needs for each image on the screen.
- images / s: how many images dwm makes per second. This only drops when dwm can't keep up anymore.

As a control, it first makes the same calls while another handle keeps the desktop open. Then nothing should be left behind.

Save your work first. The screen can stutter a lot afterwards, even when this has ended. Signing out fixes that.

.PARAMETER Rounds
How many times to create and close 1000 desktops. With 0, this creates none and only measures dwm.

.PARAMETER RestartDwm
Ends dwm.exe afterwards, and measures the new one that Windows starts. This shows whether that's enough to fix the screen
without signing out. Windows asks for administrator rights, and the screen turns black for a moment. Some programs might not
draw correctly afterwards, and Windows might end the session if dwm fails to start again.

.EXAMPLE
.\Show-DwmDesktopLeak.ps1
Creates and closes 5 x 1000 desktops.

.EXAMPLE
.\Show-DwmDesktopLeak.ps1 -RestartDwm
Does the same, and then tries to fix the screen.

.EXAMPLE
.\Show-DwmDesktopLeak.ps1 -Rounds 0 -RestartDwm
Creates no desktops, and only tries to fix the screen.
#>
[CmdletBinding(SupportsShouldProcess, ConfirmImpact = 'High')]
param(
    [ValidateRange(0, 20)] [int] $Rounds = 5,
    [switch] $RestartDwm
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-Main([int] $Count) {
    & (Join-Path $PSScriptRoot 'main.exe') $Count
    if ($LASTEXITCODE) { throw "main.exe failed with exit code $LASTEXITCODE." }
}

# Every session has its own dwm. There's none for a moment when it restarts.
function Get-DwmId {
    $session = (Get-Process -Id $PID).SessionId
    Get-Process dwm -ErrorAction Ignore | Where-Object SessionId -EQ $session | ForEach-Object Id
}

$plan = @(
    if ($Rounds) { "This creates and closes $Rounds x 1000 desktops, which slows down the screen until you sign out." }
    if ($RestartDwm) {
        'This ends dwm.exe, so the screen turns black for a moment.'
        'Windows might end the session if dwm fails to start again.'
    }
)
$question = "$($plan -join "`n")`nSave your work first. Continue?"
if ($plan -and -not $PSCmdlet.ShouldProcess(($plan -join ' '), $question, 'dwm desktop leak')) { return }

# Build

$installer = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer'
$compiler = 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'
$visualStudio = & (Join-Path $installer 'vswhere.exe') -latest -products * -requires $compiler -property installationPath
if (-not $visualStudio) { throw "Visual Studio doesn't have the workload 'Desktop development with C++'." }

# The developer shell changes the environment variables, so it gets its own PowerShell.
& (Join-Path $PSHOME 'pwsh.exe') -NoProfile -Command {
    param([string] $Installer, [string] $DeveloperShell, [string] $Folder)
    # The developer shell looks for vswhere.exe in PATH, and shows an error if it isn't there.
    $env:PATH += ";$Installer"
    & $DeveloperShell -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null
    Set-Location -LiteralPath $Folder
    cl /nologo /std:c++20 /EHsc /W4 main.cpp
    exit $LASTEXITCODE
} -args $installer, (Join-Path $visualStudio 'Common7\Tools\Launch-VsDevShell.ps1'), $PSScriptRoot
if ($LASTEXITCODE) { throw 'main.cpp could not be built.' }

# Run

Invoke-Main $Rounds

if ($RestartDwm) {
    "`nRestarting dwm..."
    $old = Get-DwmId
    Start-Process taskkill -ArgumentList '/f', '/pid', $old -Verb RunAs -WindowStyle Hidden -Wait
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ((Get-DwmId) -in $null, $old) {
        if ($clock.Elapsed.TotalSeconds -gt 30) { throw "There's no new dwm.exe after 30 seconds." }
        Start-Sleep -Milliseconds 200
    }
    # The programs draw their windows again, which would count as work for dwm.
    Start-Sleep -Seconds 5
    Invoke-Main 0
}
elseif ($Rounds) {
    "`nSign out to get back to a good state. To try it without that: .\Show-DwmDesktopLeak.ps1 -Rounds 0 -RestartDwm"
}
