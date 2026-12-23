#Requires -Version 7

param(
    [ValidateSet('Release', 'Debug')]
    [string] $Configuration = 'Release'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Cargo puts build output in the target folder of the workspace, which is the repo's root folder.
$applicationPath = [System.IO.Path]::GetFullPath(
    "..\..\target\$($Configuration.ToLowerInvariant())\rust-demo.exe", $PSScriptRoot)
if (-not (Test-Path -LiteralPath $applicationPath -PathType Leaf)) {
    Write-Host "'$applicationPath' was not found. Run Build.ps1 -Configuration $Configuration first." -ForegroundColor Red
    exit 1
}

$application = Start-Process -FilePath $applicationPath -WorkingDirectory $PSScriptRoot -Wait -PassThru
if ($application.ExitCode -ne 0) {
    Write-Host "The application exited with code $($application.ExitCode). Its log is in MyLogOutput." -ForegroundColor Red
}
exit $application.ExitCode
