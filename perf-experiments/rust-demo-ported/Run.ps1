#Requires -Version 7

param(
    [ValidateSet('Release', 'Debug')]
    [string] $Configuration = 'Release'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$applicationPath = Join-Path $PSScriptRoot "target\$($Configuration.ToLowerInvariant())\rust-demo-ported.exe"
if (-not (Test-Path -LiteralPath $applicationPath -PathType Leaf)) {
    Write-Host "'$applicationPath' was not found. Run Build.cmd -Configuration $Configuration first." -ForegroundColor Red
    exit 1
}

$application = Start-Process -FilePath $applicationPath -WorkingDirectory $PSScriptRoot -Wait -PassThru
if ($application.ExitCode -ne 0) {
    Write-Host "The application exited with code $($application.ExitCode). Its log is in MyLogOutput." -ForegroundColor Red
}
exit $application.ExitCode
