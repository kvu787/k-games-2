#Requires -Version 7

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Find-Blender {
    <# Returns the path of blender.exe, by default of the newest 5.2 in the user's program folder. #>
    param([string] $BlenderPath)

    if ($BlenderPath) {
        return (Resolve-Path -LiteralPath $BlenderPath).Path
    }
    $programFolder = Join-Path $env:USERPROFILE 'Program'
    $newest = Get-ChildItem -Path $programFolder -Directory -Filter 'blender-5.2.*' -ErrorAction SilentlyContinue |
        Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'blender.exe') } |
        Sort-Object { [version] ($_.Name -replace '^blender-([0-9.]+).*$', '$1') } |
        Select-Object -Last 1
    if (-not $newest) {
        throw "There's no Blender 5.2 in '$programFolder'. Pass the path of blender.exe with -BlenderPath."
    }
    return Join-Path $newest.FullName 'blender.exe'
}

function Install-HexGrid {
    <# Packs the add-on, and installs and enables it for whatever user profile Blender currently uses. #>
    param(
        [Parameter(Mandatory)] [string] $Blender,
        [Parameter(Mandatory)] [string] $PackageFolder
    )

    $package = Join-Path $PackageFolder 'hex_grid.zip'
    $source = Join-Path $PSScriptRoot 'addon'
    Invoke-Blender $Blender --command extension build --source-dir $source --output-filepath $package
    Invoke-Blender $Blender --command extension install-file --repo user_default --enable $package
}

function Invoke-Blender {
    $blender, $arguments = $args
    $output = & $blender @arguments 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) {
        throw "Blender failed with exit code ${LASTEXITCODE}:`n$output"
    }
}

Export-ModuleMember -Function Find-Blender, Install-HexGrid
