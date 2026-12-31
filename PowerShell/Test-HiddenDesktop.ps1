#Requires -Version 7

# Tests HiddenDesktop.psm1 with a small console program. Its windows only open on the hidden desktop.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Test([string] $Name, [scriptblock] $Code) {
    try {
        & $Code
        Write-Host "ok      $Name" -ForegroundColor Green
    }
    catch {
        $script:failed += $Name
        Write-Host "FAILED  ${Name}: $($_.Exception.Message)" -ForegroundColor Red
    }
    finally {
        Set-Location -LiteralPath $folder
        foreach ($process in $started) { $process.Dispose() }
        $started.Clear()
    }
}

function Assert-Equal($Actual, $Expected) {
    if ("$Actual" -cne "$Expected") { throw "Got '$Actual' instead of '$Expected'." }
}

function Assert-Error([string] $Pattern, [scriptblock] $Code) {
    try { & $Code | Out-Null }
    catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw "Got a different error: $($_.Exception.Message)" }
        return
    }
    throw "There was no error like '$Pattern'."
}

# Starts the test program, or another one.
function Start-Probe([string[]] $Arguments, [string] $FilePath = $probe) {
    $process = Start-OnHiddenDesktop $FilePath $Arguments output.txt errors.txt
    $started.Add($process)
    $process
}

# Runs it until the end, and returns its output.
function Invoke-Probe([string[]] $Arguments, [string] $FilePath = $probe) {
    $process = Start-Probe $Arguments $FilePath
    if (-not $process.WaitForExit(10000)) { throw 'It still runs after 10 seconds.' }
    if ($process.ExitCode) { throw "Exit code $($process.ExitCode): $(Get-Content -LiteralPath errors.txt -Raw)" }
    Get-Content -LiteralPath output.txt -Raw
}

function Wait-ForFile([string] $Path) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (-not (Test-Path -LiteralPath $Path)) {
        if ($clock.Elapsed.TotalSeconds -gt 10) { throw "There's no '$Path' after 10 seconds." }
        Start-Sleep -Milliseconds 10
    }
}

$startFolder = Get-Location
$folder = Join-Path ([IO.Path]::GetTempPath()) "hidden_desktop-$(New-Guid)"
$module = Join-Path $PSScriptRoot 'HiddenDesktop.psm1'
$probe = Join-Path $folder 'probe.exe'
$powershell = (Get-Process -Id $PID).Path
$started = [Collections.Generic.List[IDisposable]]::new()
$failed = @()
$passed = $false
try {
    New-Item -ItemType Directory -Path $folder | Out-Null
    Set-Location -LiteralPath $folder
    rustc --edition 2024 (Join-Path $PSScriptRoot 'Test-HiddenDesktop.rs') -o $probe
    if ($LASTEXITCODE) { throw 'The test program could not be built.' }
    Import-Module $module -Force

    # Starting a program

    Test 'The program runs on the hidden desktop' {
        Assert-Equal (Invoke-Probe 'desktop') "hidden_$PID"
    }

    Test 'The object has the process ID and the name of the desktop' {
        $process = Start-Probe 'sleep', '20000'
        Assert-Equal (Get-Process -Id $process.Id).Path $probe
        Assert-Equal $process.Desktop "hidden_$PID"
    }

    Test 'The desktop stays open, because desktops that disappear slow down Windows' {
        Add-Type -Namespace Test -Name Desktop -MemberDefinition '
            [DllImport("user32.dll", CharSet = CharSet.Unicode)]
            public static extern IntPtr OpenDesktopW(string name, int flags, bool inheritHandle, uint access);
            [DllImport("user32.dll")]
            public static extern bool CloseDesktop(IntPtr desktop);'
        Invoke-Probe 'desktop' | Out-Null
        foreach ($process in $started) { $process.Dispose() }
        $DESKTOP_READOBJECTS = 1
        $desktop = [Test.Desktop]::OpenDesktopW("hidden_$PID", 0, $false, $DESKTOP_READOBJECTS)
        Assert-Equal ($desktop -ne 0) $true
        [Test.Desktop]::CloseDesktop($desktop) | Out-Null
    }

    Test 'Arguments arrive as they are' {
        $arguments = 'a b', '', 'a"b', 'c:\x y\', 'c:\x\', 'a\\"b', '\\', "tab`there", 'a\"', '"', "line`nbreak", '*.exe', '%PATH%',
            "caf$([char] 0xE9)"
        Assert-Equal (Invoke-Probe $arguments) "$($arguments.Count):$(($arguments | ForEach-Object { "[$_]" }) -join '')"
        Assert-Equal (Invoke-Probe @()) '0:'
        Assert-Equal (Invoke-Probe $null) '0:'
        Assert-Error 'null character' { Start-Probe "a`0b" }
    }

    Test 'Names without a folder are only looked up in PATH' {
        # Windows would also look in the folder where this PowerShell started.
        New-Item -ItemType Directory -Path in_path, start | Out-Null
        Copy-Item -LiteralPath $probe -Destination in_path\both.exe
        Copy-Item -LiteralPath $probe -Destination start\both.exe
        Copy-Item -LiteralPath $probe -Destination start\only_start.exe
        $script = "`$env:PATH = '$folder\in_path;' + `$env:PATH; Remove-Item Env:NoDefaultCurrentDirectoryInExePath -ErrorAction Ignore;" +
            "Import-Module '$module'; `$process = Start-OnHiddenDesktop both 'program' '$folder\both.txt' NUL; `$process.WaitForExit(10000);" +
            "`$process.Dispose(); try { Start-OnHiddenDesktop only_start @() NUL NUL } catch { `"`$_`" }"
        $info = [Diagnostics.ProcessStartInfo]@{ FileName = $powershell; WorkingDirectory = "$folder\start"; RedirectStandardOutput = $true }
        '-NoProfile', '-Command', $script | ForEach-Object { $info.ArgumentList.Add($_) }
        $other = [Diagnostics.Process]::Start($info)
        $text = $other.StandardOutput.ReadToEnd().Trim() -replace '\s+', ' '
        Assert-Equal (Get-Content both.txt) "$folder\in_path\both.exe"
        Assert-Equal $text "True 'only_start' doesn't exist, or it isn't a program."
    }

    Test 'Programs can have all kinds of paths' {
        $name = Split-Path $probe -LeafBase
        New-Item -ItemType Directory -Path 'odd [1]' | Out-Null
        Copy-Item -LiteralPath $probe -Destination 'odd [1]'
        foreach ($path in ".\$name", "..\$(Split-Path $folder -Leaf)\$name.exe", "$($folder[0]):$name.exe", "\\?\$probe",
            "odd [1]\$name") {
            Assert-Equal (Invoke-Probe 'x' $path) '1:[x]'
        }
        # The brackets are a part of the name, and not a pattern that also matches this folder.
        New-Item -ItemType Directory -Path 'odd 1' | Out-Null
        Copy-Item -LiteralPath $probe -Destination 'odd 1'
        Copy-Item -LiteralPath $probe -Destination 'odd 1\other.exe'
        Assert-Equal (Invoke-Probe 'program' "odd [1]\$name.exe") "$folder\odd [1]\$name.exe"
        Assert-Error "doesn't exist" { Start-Probe 'x' 'odd [1]\other.exe' }
        # Relative paths start at the current folder, even if the current location is something else.
        Set-Location HKCU:\
        Assert-Equal (Start-Probe 'x' ".\$name").WaitForExit(10000) $true
        Assert-Equal (Get-Content -LiteralPath "$folder\output.txt") '1:[x]'
    }

    Test 'Errors say what could not start' {
        Set-Content old.txt 'previous'
        Assert-Error "'.\\nothing.exe' doesn't exist" { Start-OnHiddenDesktop .\nothing.exe @() old.txt NUL }
        Assert-Equal (Get-Content old.txt) 'previous'
        Set-Content broken.exe 'x'
        Assert-Error "Can't start '.*\\broken.exe' in '$([regex]::Escape($folder))'" { Start-Probe @() .\broken.exe }
        Set-Content batch.cmd '@echo off'
        Assert-Error 'is a batch file' { Start-Probe 'a&ver' .\batch.cmd }
    }

    Test 'The program starts in the current folder' {
        New-Item -ItemType Directory -Path 'other folder' | Out-Null
        Set-Location 'other folder'
        Assert-Equal (Invoke-Probe 'folder') (Join-Path $folder 'other folder')
    }

    Test 'Output and errors can go to one file or to two' {
        $process = Start-OnHiddenDesktop $probe 'lines' one.txt .\ONE.txt
        $started.Add($process)
        $process.WaitForExit(10000) | Out-Null
        Assert-Equal (Get-Content one.txt).Count 400
        Invoke-Probe 'lines' | Out-Null
        Assert-Equal (Get-Content output.txt).Count 200
        Assert-Equal (Get-Content errors.txt).Count 200
    }

    Test 'Two handles cannot overwrite each other in one file' {
        New-Item -ItemType HardLink -Path link.txt -Target (New-Item target.txt) | Out-Null
        foreach ($other in "\\?\$folder\target.txt", 'link.txt') {
            Assert-Error 'being used by another process' { $started.Add((Start-OnHiddenDesktop $probe 'lines' target.txt $other)) }
        }

        $process = Start-OnHiddenDesktop $probe 'sleep', '20000' target.txt NUL
        $started.Add($process)
        Assert-Error 'being used by another process' { $started.Add((Start-OnHiddenDesktop $probe 'lines' target.txt NUL)) }
        # Other programs can still read it.
        Get-Content target.txt | Out-Null
        $process.Dispose()
    }

    Test 'Reading input ends immediately' {
        Assert-Equal (Invoke-Probe 'read') '0 bytes'
    }

    Test 'The program does not share the console of PowerShell' {
        Assert-Equal (Invoke-Probe 'console') 1
    }

    Test 'The program only inherits its own files' {
        $other = [IO.File]::Open("$folder\other", 'Create', 'Write', [IO.FileShare]::Inheritable)
        $started.Add($other)
        $process = Start-Probe 'sleep', '20000'
        $other.Dispose()
        Remove-Item -LiteralPath other
        $process.Dispose()
    }

    Test 'Two threads can start programs at the same moment' {
        # In its own PowerShell, because this can only fail while the desktop isn't open yet.
        $results = & $powershell -NoProfile -Args $module, $probe -Command {
            param($module, $probe)
            Import-Module $module
            $barrier = [Threading.Barrier]::new(2)
            1..2 | ForEach-Object -Parallel {
                Import-Module $using:module
                ($using:barrier).SignalAndWait()
                try {
                    (Start-OnHiddenDesktop $using:probe @() NUL NUL).Dispose()
                    'ok'
                }
                catch { "$_" }
            }
        }
        Assert-Equal ($results -join ' ') 'ok ok'
    }

    Test 'Get-Help shows the help' {
        foreach ($command in Get-Command -Module HiddenDesktop) {
            $help = Get-Help $command -Full
            # Without a synopsis, this would be the syntax.
            Assert-Equal ($help.Synopsis -match '\.$') $true
            Assert-Equal @($help.parameters.parameter | Where-Object { -not $_.PSObject.Properties['description'] }).Count 0
            Assert-Equal (@($help.examples.example).Count -ge 1) $true
        }
    }

    Test 'It also works in another window station, such as the one of a service' {
        $text = & $powershell -NoProfile -Args $module, $probe -Command {
            param($module, $probe)
            Add-Type -Namespace Test -Name Station -MemberDefinition '
                [DllImport("user32.dll", CharSet = CharSet.Unicode)]
                public static extern IntPtr CreateWindowStationW(string name, int flags, uint access, IntPtr security);
                [DllImport("user32.dll")]
                public static extern bool SetProcessWindowStation(IntPtr station);'
            $MAXIMUM_ALLOWED = 0x02000000
            $station = [Test.Station]::CreateWindowStationW([NullString]::Value, 0, $MAXIMUM_ALLOWED, 0)
            [Test.Station]::SetProcessWindowStation($station)
            Import-Module $module
            $process = Start-OnHiddenDesktop $probe @() NUL NUL
            $process.WaitForExit(10000)
            $process.ExitCode
        }
        Assert-Equal ($text -join ' ') 'True True 0'
    }

    # Pictures

    Test 'A picture shows the largest window, and Save-HiddenWindow returns all of them' {
        $SS_LEFT = 0
        $process = Start-Probe 'windows', $SS_LEFT, "$folder\text"
        Wait-ForFile text
        $windows = Save-HiddenWindow $process text.png 3> warning.txt
        Assert-Equal ($windows -join ', ') 'Main (400x300), Message (200x100)'
        Assert-Equal (Get-Content warning.txt) ''
        $picture = [Drawing.Image]::FromFile("$folder\text.png")
        $started.Add($picture)
        Assert-Equal "$($picture.Width)x$($picture.Height)" '400x300'
    }

    Test 'An empty picture shows a warning' {
        $SS_BLACKRECT = 4
        $process = Start-Probe 'windows', $SS_BLACKRECT, "$folder\rectangle"
        Wait-ForFile rectangle
        Save-HiddenWindow $process rectangle.png 3> warning.txt | Out-Null
        Assert-Equal ((Get-Content warning.txt -Raw) -match 'The picture is empty') $true
        # This is really what's in the window. A picture that didn't work would be black or white.
        $picture = [Drawing.Bitmap]::FromFile("$folder\rectangle.png")
        $started.Add($picture)
        Assert-Equal $picture.GetPixel(200, 150).ToArgb() ([Drawing.SystemColors]::ControlDarkDark.ToArgb())
    }

    Test 'There is no picture without a window' {
        $process = Start-Probe 'sleep', '20000'
        Assert-Error 'has no visible window' { Save-HiddenWindow $process none.png }
        $process.Kill()
        Assert-Error 'has already ended' { Save-HiddenWindow $process none.png }
    }

    # Invoke-OnHiddenDesktop

    Test 'A program that keeps running gets a picture, and ends' {
        New-Item -ItemType Directory -Path invoke | Out-Null
        Set-Location invoke
        $result = Invoke-OnHiddenDesktop $probe 'windows', '0', "$folder\invoked" -Seconds 2 -Folder .\files
        Assert-Equal $result.HasEnded $false
        Assert-Equal $result.ExitCode ''
        Assert-Equal ($result.Windows -join ', ') 'Main (400x300), Message (200x100)'
        Assert-Equal $result.Picture "$folder\invoke\files\window.png"
        Assert-Equal (Test-Path $result.Picture) $true
        # That only works if nothing has them open anymore.
        Remove-Item $result.Output, $result.Errors
    }

    Test 'A program that ends returns its exit code immediately' {
        Set-Content window.png 'from an earlier run'
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $result = Invoke-OnHiddenDesktop $probe 'exit', '7' -Seconds 30 -Folder .
        Assert-Equal ($clock.Elapsed.TotalSeconds -lt 10) $true
        Assert-Equal "$($result.HasEnded) $($result.ExitCode) $($result.Windows.Count) $($result.Picture)" 'True 7 0 '
        Assert-Equal (Test-Path window.png) $false
    }

    Test 'A program without a window only gets a warning' {
        $result = Invoke-OnHiddenDesktop $probe 'sleep', '20000' -Seconds 1 3> warning.txt
        Assert-Equal "$($result.HasEnded) $($result.ExitCode) $($result.Windows.Count) $($result.Picture)" 'False  0 '
        Assert-Equal (Get-Content warning.txt) "There's no picture. The program has no visible window."
        Remove-Item -LiteralPath (Split-Path $result.Output) -Recurse
    }

    # Waiting and cleaning up

    Test 'The exit code arrives' {
        $process = Start-Probe 'exit', '7'
        Assert-Equal $process.WaitForExit(10000) $true
        Assert-Equal $process.ExitCode 7
        $process.Dispose()
        Assert-Equal $process.ExitCode 7
    }

    Test 'There is no exit code while the program runs' {
        $process = Start-Probe 'sleep', '20000'
        Assert-Equal ($null -eq $process.ExitCode) $true
        $process.Dispose()
        Assert-Equal $process.ExitCode 1
    }

    Test 'WaitForExit waits forever without a number' {
        $process = Start-Probe 'sleep', '300'
        Assert-Equal $process.WaitForExit(0) $false
        Assert-Equal $process.WaitForExit() $true
    }

    Test 'A crash ends the program' {
        $process = Start-Probe 'crash'
        Assert-Equal $process.WaitForExit(10000) $true
        Assert-Equal $process.ExitCode (0xC0000005)
    }

    Test 'Windows Error Reporting does not look at crashes, which would take a second' {
        $JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION = 0x400
        $flags = [int] (Invoke-Probe 'job')
        Assert-Equal ($flags -band $JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION) $JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
    }

    Test 'A missing DLL ends the program, and the error mode of PowerShell stays the same' {
        $bytes = [IO.File]::ReadAllBytes($probe)
        $text = [Text.Encoding]::Latin1.GetString($bytes) -replace 'user32\.dll', 'user3x.dll'
        [IO.File]::WriteAllBytes("$folder\missing_dll.exe", [Text.Encoding]::Latin1.GetBytes($text))
        Add-Type -Namespace Test -Name ErrorMode -MemberDefinition '
            [DllImport("kernel32.dll")]
            public static extern uint GetErrorMode();
            [DllImport("kernel32.dll")]
            public static extern uint SetErrorMode(uint mode);'
        # The program would inherit it, and PowerShell may already have the right one.
        $before = [Test.ErrorMode]::SetErrorMode(0)
        try {
            $process = Start-Probe @() .\missing_dll.exe
            Assert-Equal ([Test.ErrorMode]::GetErrorMode()) 0
            Assert-Equal $process.WaitForExit(3000) $true
            Assert-Equal $process.ExitCode (0xC0000135)
        }
        finally { [Test.ErrorMode]::SetErrorMode($before) | Out-Null }
    }

    Test 'WaitForExit also waits for what the program started' {
        New-Item -ItemType Directory -Path waiting | Out-Null
        $process = Start-Probe 'children', "$folder\waiting", '2', '700'
        Assert-Equal $process.WaitForExit(200) $false
        Assert-Equal $process.WaitForExit(10000) $true
        Remove-Item -LiteralPath waiting -Recurse
    }

    Test 'Kill and Dispose also end what the program started' {
        foreach ($method in 'Kill', 'Dispose') {
            New-Item -ItemType Directory -Path $method | Out-Null
            $process = Start-Probe 'children', "$folder\$method", '3', '20000'
            Wait-ForFile "$folder\$method\2"
            $process.$method()
            # That only works if nothing has them open anymore.
            Remove-Item -LiteralPath $method -Recurse
        }
        $process.Dispose()
    }

    Test 'Dispose also ends what a PowerShell from the Microsoft Store started' {
        # This one is usually from there. If not, the test can't fail.
        $process = Start-Probe @('-NoProfile', '-Command', "& '$probe' hold '$folder\nested' 20000") $powershell
        Wait-ForFile "$folder\nested"
        $process.Dispose()
        Remove-Item -LiteralPath nested
    }

    Test 'Kill also works with many processes' {
        New-Item -ItemType Directory -Path many | Out-Null
        $process = Start-Probe 'children', "$folder\many", '30', '20000'
        Wait-ForFile "$folder\many\29"
        $process.Kill()
        Remove-Item -LiteralPath many -Recurse
    }

    Test 'A changed module asks for a new PowerShell, and an unchanged one does not' {
        New-Item -ItemType Directory -Path copy | Out-Null
        Copy-Item -LiteralPath $module, (Join-Path $PSScriptRoot 'HiddenProcess.cs') -Destination copy
        Import-Module .\copy\HiddenDesktop.psm1 -Force
        $code = Get-Content -LiteralPath copy\HiddenProcess.cs -Raw
        $code.Replace('public int Id', 'public long Id') | Set-Content copy\HiddenProcess.cs -NoNewline
        Assert-Error 'Open a new PowerShell' { Import-Module .\copy\HiddenDesktop.psm1 -Force }
        Import-Module $module -Force
    }

    Test 'The program ends together with its PowerShell' {
        $script = "Import-Module '$module'; `$process = Start-OnHiddenDesktop '$probe' 'hold', '$folder\held', '20000' NUL NUL;" +
            "while (-not (Test-Path '$folder\held')) { Start-Sleep -Milliseconds 10 }"
        & $powershell -NoProfile -Command $script
        Start-Sleep -Milliseconds 200
        Remove-Item -LiteralPath held
    }

    if ($failed) { throw "Failed: $($failed -join ', ')" }
    $passed = $true
}
catch {
    Write-Host $_.Exception.Message -ForegroundColor Red
}
finally {
    foreach ($process in $started) { $process.Dispose() }
    Set-Location -LiteralPath $startFolder
    if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse -Force }
    if (-not $passed) { exit 1 }
}
Write-Host 'ALL PASSED' -ForegroundColor Green
