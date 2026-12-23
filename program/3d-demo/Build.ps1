#Requires -Version 7

param(
    [ValidateSet('Release', 'Debug')]
    [string] $Configuration = 'Release'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Set-Location -LiteralPath $PSScriptRoot

# Cargo calls its debug profile "dev".
$cargoProfile = if ($Configuration -eq 'Debug') { 'dev' } else { 'release' }
cargo build --locked --profile $cargoProfile
exit $LASTEXITCODE
