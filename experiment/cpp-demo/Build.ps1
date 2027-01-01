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

        [string[]] $Argument = @()
    )

    # Tests read Assets\Settings.json from the folder that they run in.
    Push-Location -LiteralPath $buildDirectory
    $stopwatch = [Diagnostics.Stopwatch]::StartNew()
    try {
        # Some tests open a window, and one of them covers the whole screen. This doesn't show them to the user.
        $result = Invoke-OnHiddenDesktop ".\$Program.exe" $Argument -Seconds 120 -Folder (Join-Path $logFolderPath $Name)
    }
    finally {
        Pop-Location
    }
    $passed = $result.HasEnded -and $result.ExitCode -eq 0
    $seconds = $stopwatch.Elapsed.TotalSeconds.ToString('0.00', [cultureinfo]::InvariantCulture)
    if ($passed) {
        Write-Host "Passed  $Name ($seconds s)"
    }
    else {
        $reason = if ($result.HasEnded) { "exit code $($result.ExitCode)" } else { 'timed out' }
        Write-Host "FAILED  $Name ($seconds s, $reason)" -ForegroundColor Red
        Get-Content -LiteralPath $result.Output, $result.Errors | Out-Host
    }
    return $passed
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
        Import-Module (Join-Path $PSScriptRoot '..\..\tool\HiddenDesktop\HiddenDesktop.psm1') -Force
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
