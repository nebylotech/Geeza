@echo off
setlocal

rem Convenience wrapper around bump_version.ps1.
rem   bump_version.bat 0.2.0-alpha
rem   bump_version.bat -Bump minor
rem   bump_version.bat 0.2.0-alpha -DryRun
call powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bump_version.ps1" %*
if %errorlevel% neq 0 pause
