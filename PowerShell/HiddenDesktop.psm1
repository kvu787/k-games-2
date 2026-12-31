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

Add-Type -LiteralPath (Join-Path $PSScriptRoot 'HiddenProcess.cs')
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
