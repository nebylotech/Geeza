@echo off
setlocal
cd /d "%~dp0"

echo [1/2] Checking dependencies...
if not exist "node_modules" (
    call npm install
    if errorlevel 1 goto :fail
)

echo [2/2] Building GEEZA NSIS installer...
call npm run tauri build -- --bundles nsis
if errorlevel 1 goto :fail

echo.
echo Installer built successfully:
echo   %cd%\src-tauri\target\release\bundle\nsis\
if exist "src-tauri\target\release\bundle\nsis" (
    explorer "src-tauri\target\release\bundle\nsis"
)
echo.
pause
exit /b 0

:fail
echo.
echo Build failed!
pause
exit /b 1
