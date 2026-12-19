# Development rules

## Style

- For single and double quotes, only use the ASCII forms: `'`, `"`
- Never use these: `“`, `”`, `‘`, `’`, etc.

## PowerShell

All PowerShell scripts must:

- Run on Powershell 7 or higher.
- Use `Set-StrictMode -Version Latest`.
- Use `$ErrorActionPreference = 'Stop'`.

## Application compatibility

Do not attempt to maintain any sort of application compatibility between different commits of the repo because this creates unwanted complexity.

## Platform compatibility

- Support Windows 11 x64 as the only development platform.
- Support Windows 11 x64 as the only target platform.

# License

- This repo is free software under the GNU General Public License, version 3 or (at your option)
  any later version.
- SPDX license identifier = `GPL-3.0-or-later`
- See [LICENSE.txt](LICENSE.txt)
