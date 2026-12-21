@echo off
title GEEZA Dev Runner

net session >nul 2>&1
if %errorlevel% neq 0 (
    echo Requesting administrator privileges...
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)

cd /d "%~dp0"
echo ========================================
echo   GEEZA - Tauri Dev Mode (Admin)
echo ========================================
echo.

call npm run tauri dev
if %errorlevel% neq 0 (
    echo.
    echo [ERROR] Exited with code %errorlevel%
    pause
)
