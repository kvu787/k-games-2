#Requires -Version 7

# Installs the add-on into Blender and enables it. Run it again to update.

param([string] $BlenderPath)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$packageFolder = $null
try {
    Import-Module (Join-Path $PSScriptRoot 'HexGrid.psm1') -Force
    $blender = Find-Blender $BlenderPath

    # An open Blender would keep the old version, and could undo the change to the preferences when it closes.
    if (Get-Process -Name 'blender' -ErrorAction SilentlyContinue) {
        throw 'Blender is running. Save your work, close it, and run this again.'
    }

    $packageFolder = Join-Path ([IO.Path]::GetTempPath()) "hex_grid-$(New-Guid)"
    New-Item -ItemType Directory -Path $packageFolder | Out-Null
    Install-HexGrid -Blender $blender -PackageFolder $packageFolder
    Write-Host "Installed Hex Grid into $blender" -ForegroundColor Green
    Write-Host "In Blender's 3D viewport, press N and click the Hex Grid tab."
}
catch {
    Write-Host $_.Exception.Message -ForegroundColor Red
    exit 1
}
finally {
    if ($packageFolder -and (Test-Path -LiteralPath $packageFolder)) {
        Remove-Item -LiteralPath $packageFolder -Recurse -Force
    }
}
