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
# The desktop is in the same window station as the user's own one, so programs there can affect the user's mouse and clipboard.
# A separate window station would prevent that, but Windows doesn't draw the windows in it. Every picture would be black, and
# dialogs from Windows Forms would fail.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

try {
    # With -LiteralPath, the same code in another folder would count as different.
    Add-Type -TypeDefinition (Get-Content -LiteralPath (Join-Path $PSScriptRoot 'HiddenProcess.cs') -Raw)
}
catch {
    if ('HiddenProcess' -as [type]) {
        throw 'HiddenProcess.cs has changed, but .NET cannot replace the code that is already loaded. Open a new PowerShell.'
    }
    throw
}
Add-Type -AssemblyName System.Drawing.Common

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
    Invoke-OnHiddenDesktop is easier if you only want to run a program for some time and see what happens.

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
    Save-HiddenWindow saves a picture of a window on that desktop.

    To press keys, open the desktop with OpenDesktopW, find the window with EnumDesktopWindows, and send it keys with
    PostMessageW. With WM_CLOSE, that also closes the window, like a click on its X. SendInput doesn't work.

    These are different from windows on the user's desktop:
    - They're never the foreground window, although they get the focus. Some games pause then or ignore their input.
    - Direct3D tells the program that nobody can see its window: Present returns DXGI_STATUS_OCCLUDED. That isn't an error, and
      drawing still works, but some programs stop drawing then.

    Programs there can still affect the user:
    - They share the clipboard with the user. A program that copies something overwrites what the user copied.
    - ClipCursor also limits where the user can move the mouse. Many games with a first-person view use it.
    - The user hears their sound.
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
    try { return [HiddenProcess]::new($program, $commandLine, $folder, $output, $errors) }
    catch { throw "Can't start '$program' in '$folder': $($_.Exception.GetBaseException().Message)" }
}

function Save-HiddenWindow {
    <#
    .SYNOPSIS
    Saves a picture of the largest window of a program from Start-OnHiddenDesktop.

    .DESCRIPTION
    The program needs some time to open its window and to draw in it, so wait before you use this.

    This returns the title and the size of each visible window. If there's more than one, the smaller ones can be messages that
    the program waits for, and the picture doesn't show them.

    Windows can't capture OpenGL there, so the picture would be empty. This shows a warning then. Blender can draw with Vulkan
    instead, if you start it with --gpu-backend vulkan.

    .PARAMETER Process
    The object that Start-OnHiddenDesktop returned.

    .PARAMETER Path
    The PNG file. It's replaced if it exists.

    .EXAMPLE
    Save-HiddenWindow $process $env:TEMP\window.png
    #>
    param(
        [Parameter(Mandatory)] [HiddenProcess] $Process,
        [Parameter(Mandatory)] [string] $Path
    )

    $file = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($Path)
    $capture = $Process.CaptureWindow()
    try {
        $picture = [Drawing.Image]::FromHbitmap($capture.Bitmap)
    } finally {
        [void] [HiddenProcess]::DeleteObject($capture.Bitmap)
    }
    try {
        $picture.Save($file, [Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $picture.Dispose()
    }
    if ($capture.IsOneColor) {
        Write-Warning ("The picture is empty: everything inside the window has the same color. Maybe the program hasn't drawn " +
            "anything yet, or it uses OpenGL, which Windows can't capture there. Start Blender with --gpu-backend vulkan.")
    }
    $capture.Windows
}

function Invoke-OnHiddenDesktop {
    <#
    .SYNOPSIS
    Runs a program on a desktop that isn't on the screen, and returns what happened.

    .DESCRIPTION
    This is the easiest way to look at a program with a window. It gives the program some time. If the program still runs
    afterwards, this saves a picture of its largest window, and ends the program and everything that it started.

    This returns an object with:
    - HasEnded: whether the program ended by itself in that time.
    - ExitCode: empty if it didn't end by itself.
    - Windows: the title and the size of each window that was still open. If there's more than one, the smaller ones can be
      messages that the program waits for.
    - Output, Errors, Picture: the paths of these files. There's no picture if the program ended by itself or has no window.

    .PARAMETER FilePath
    The path of a program, or the name of one in PATH. Batch files don't work.

    .PARAMETER ArgumentList
    Every element is one argument, also if it has spaces. Start-Process would split it.

    .PARAMETER Seconds
    How long the program can run. This returns earlier if the program ends.

    .PARAMETER Folder
    Where to put output.txt, errors.txt and window.png. They're replaced if they exist. Without this, they go to a new folder in
    the temporary folder.

    .EXAMPLE
    Invoke-OnHiddenDesktop .\main.exe -Seconds 5

    .EXAMPLE
    Invoke-OnHiddenDesktop blender '--gpu-backend', 'vulkan', '--factory-startup' -Seconds 10

    .NOTES
    Get-Help Start-OnHiddenDesktop -Full says what's different on that desktop. That function is for everything that this one
    can't do, such as running several programs at once or pressing keys.
    #>
    param(
        [Parameter(Mandatory)] [string] $FilePath,
        [string[]] $ArgumentList = @(),
        [Parameter(Mandatory)] [ValidateRange('Positive')] [int] $Seconds,
        [string] $Folder = (Join-Path ([IO.Path]::GetTempPath()) "hidden_desktop-$(New-Guid)")
    )

    $files = $PSCmdlet.GetUnresolvedProviderPathFromPSPath($Folder)
    [void] [IO.Directory]::CreateDirectory($files)
    $output, $errors, $picture = 'output.txt', 'errors.txt', 'window.png' | ForEach-Object { Join-Path $files $_ }
    [IO.File]::Delete($picture)

    $windows = @()
    $process = Start-OnHiddenDesktop $FilePath $ArgumentList $output $errors
    try {
        $hasEnded = $process.WaitForExit($Seconds * 1000)
        if (-not $hasEnded) {
            try { $windows = @(Save-HiddenWindow $process $picture) }
            catch { Write-Warning "There's no picture. $($_.Exception.GetBaseException().Message)" }
        }
        [pscustomobject] @{
            HasEnded = $hasEnded
            ExitCode = $process.ExitCode
            Windows = $windows
            Output = $output
            Errors = $errors
            Picture = $windows ? $picture : $null
        }
    }
    finally { $process.Dispose() }
}

Export-ModuleMember -Function Invoke-OnHiddenDesktop, Start-OnHiddenDesktop, Save-HiddenWindow
