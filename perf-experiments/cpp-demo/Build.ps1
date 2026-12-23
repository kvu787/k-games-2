#Requires -Version 7

param(
    [switch] $Test,
    [ValidateSet('Release', 'Debug')]
    [string] $Configuration = 'Release'
)

Set-StrictMode -Version Latest

$ErrorActionPreference = 'Stop'

Set-Location -LiteralPath $PSScriptRoot

function Invoke-Test {
    param(
        [Parameter(Mandatory)]
        [string] $Name,

        [Parameter(Mandatory)]
        [string] $Program,

        [string] $Argument = ''
    )

    # Tests read Assets\Settings.json from the folder that they run in.
    $startInfo = [Diagnostics.ProcessStartInfo]::new((Join-Path $buildDirectory "$Program.exe"), $Argument)
    $startInfo.WorkingDirectory = $buildDirectory
    $startInfo.UseShellExecute = $false
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true

    $stopwatch = [Diagnostics.Stopwatch]::StartNew()
    $process = [Diagnostics.Process]::Start($startInfo)
    try {
        # Read both while the test runs, so that it can't block on a full pipe.
        $output = $process.StandardOutput.ReadToEndAsync()
        $errors = $process.StandardError.ReadToEndAsync()
        $finished = $process.WaitForExit(120000)
        if (-not $finished) {
            $process.Kill($true)
        }
        $process.WaitForExit()
        $passed = $finished -and $process.ExitCode -eq 0
        $seconds = $stopwatch.Elapsed.TotalSeconds.ToString('0.00', [cultureinfo]::InvariantCulture)
        if ($passed) {
            Write-Host "Passed  $Name ($seconds s)"
        }
        else {
            $reason = if ($finished) { "exit code $($process.ExitCode)" } else { 'timed out' }
            Write-Host "FAILED  $Name ($seconds s, $reason)" -ForegroundColor Red
            Write-Host ($output.Result + $errors.Result).TrimEnd()
        }
        return $passed
    }
    finally {
        $process.Dispose()
    }
}

$transcriptStarted = $false
try {
    $logFolderPath = Join-Path $PSScriptRoot ('MyLogOutput\' + (Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'))
    New-Item -ItemType Directory -Path $logFolderPath -ErrorAction Stop | Out-Null
    Start-Transcript -LiteralPath (Join-Path $logFolderPath 'Build.log') | Out-Null
    $transcriptStarted = $true
    Write-Host "Build logs: $logFolderPath"
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $vswhere -PathType Leaf)) {
        throw 'Visual Studio Installer''s vswhere.exe was not found. Install Visual Studio 2026 with the Desktop development with C++ workload.'
    }

    $msbuild = & $vswhere `
        -latest `
        -products '*' `
        -version '[18.0,19.0)' `
        -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 `
        -find 'MSBuild\Current\Bin\amd64\MSBuild.exe'

    if ($LASTEXITCODE -ne 0 -or -not $msbuild) {
        throw 'Visual Studio 2026 with the Desktop development with C++ workload was not found.'
    }

    # Route native output through PowerShell so Start-Transcript records it.
    & $msbuild 'cpp-demo.slnx' -maxCpuCount -nologo -verbosity:minimal "-property:Configuration=$Configuration" '-property:Platform=x64' | Out-Host
    if ($LASTEXITCODE -ne 0) {
        throw "MSBuild exited with code $LASTEXITCODE."
    }

    if ($Test) {
        $buildDirectory = Join-Path $PSScriptRoot "MyBuildOutput\$Configuration"
        $results = @(
            Invoke-Test UVSphereGeometry UVSphereTests
            Invoke-Test PaintGeometryIntegration PaintGeometryIntegrationTests
            Invoke-Test SettingsContract SettingsTests
            Invoke-Test SettingsJsonContract SettingsJsonTests
            Invoke-Test RenderPipelineGpuHardware RenderPipelineGpuTests
            Invoke-Test RenderPipelineGpuWarp RenderPipelineGpuTests '--warp'
            Invoke-Test StationaryCarMode RenderPipelineGpuTests '--stationary-car-only'
            Invoke-Test ApplicationWindowLifecycle ApplicationSmokeTests
            Invoke-Test SimplePaintContract SimplePaintTests
            Invoke-Test SimplePaintGpuHardware SimplePaintGpuTests
            Invoke-Test SimplePaintGpuWarp SimplePaintGpuTests '--warp'
            Invoke-Test OrthographicTransforms OrthographicTransformTests
        )
        $failedCount = @($results | Where-Object { -not $_ }).Count
        if ($failedCount -ne 0) {
            throw "$failedCount of $($results.Count) tests failed."
        }
        Write-Host "All $($results.Count) tests passed."
    }
}
catch {
    Write-Host
    Write-Host $_.Exception.Message -ForegroundColor Red
    Write-Host 'Build failed. Review the messages above.' -ForegroundColor Red
    exit 1
}
finally {
    if ($transcriptStarted) { Stop-Transcript | Out-Null }
}
