@echo off
pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0Install.ps1" %*
set result=%errorlevel%
pause
exit /b %result%
