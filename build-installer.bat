@echo off
setlocal enabledelayedexpansion
cd /d "%~dp0"

for /f "usebackq delims=" %%v in (`powershell -NoProfile -Command "(Get-Content package.json -Raw | ConvertFrom-Json).version"`) do set "VERSION=%%v"
if "%VERSION%"=="" set "VERSION=0.0.0"

set "OUT_DIR=%cd%\dist-releases"
if not exist "%OUT_DIR%" mkdir "%OUT_DIR%"

echo ========================================
echo   GEEZA v%VERSION% - Windows Release Build
echo ========================================
echo.

echo [1/4] Checking dependencies...
if not exist "node_modules" (
    call npm install
    if errorlevel 1 goto :fail
)

echo [2/4] Building Windows x64 (NSIS installer)...
call npm run tauri build -- --target x86_64-pc-windows-msvc --bundles nsis
if errorlevel 1 goto :fail

for %%f in ("src-tauri\target\x86_64-pc-windows-msvc\release\bundle\nsis\*.exe") do (
    copy /y "%%f" "%OUT_DIR%\GEEZA_%VERSION%_windows-x64-setup.exe" >nul
)

echo [3/4] Packaging Windows x64 Portable...
if exist "src-tauri\target\x86_64-pc-windows-msvc\release\geeza.exe" (
    powershell -NoProfile -Command "Compress-Archive -Path 'src-tauri\target\x86_64-pc-windows-msvc\release\geeza.exe' -DestinationPath '%OUT_DIR%\GEEZA_%VERSION%_windows-x64-portable.zip' -Force"
)

echo [4/4] Checking Windows ARM64 target...
rustup target list --installed | findstr /i "aarch64-pc-windows-msvc" >nul 2>&1
if errorlevel 1 (
    echo   [SKIP] aarch64-pc-windows-msvc target is not installed locally.
    echo          To build ARM64 locally: rustup target add aarch64-pc-windows-msvc
    echo          (ARM64 is built automatically in GitHub Actions.)
) else (
    echo   Building Windows ARM64 (NSIS installer)...
    call npm run tauri build -- --target aarch64-pc-windows-msvc --bundles nsis
    if errorlevel 1 goto :fail
    for %%f in ("src-tauri\target\aarch64-pc-windows-msvc\release\bundle\nsis\*.exe") do (
        copy /y "%%f" "%OUT_DIR%\GEEZA_%VERSION%_windows-arm64-setup.exe" >nul
    )
    if exist "src-tauri\target\aarch64-pc-windows-msvc\release\geeza.exe" (
        powershell -NoProfile -Command "Compress-Archive -Path 'src-tauri\target\aarch64-pc-windows-msvc\release\geeza.exe' -DestinationPath '%OUT_DIR%\GEEZA_%VERSION%_windows-arm64-portable.zip' -Force"
    )
)

echo.
echo Release artifacts ready in:
echo   %OUT_DIR%\
dir /b "%OUT_DIR%"
if exist "%OUT_DIR%" explorer "%OUT_DIR%"
echo.
pause
exit /b 0

:fail
echo.
echo Build failed!
pause
exit /b 1
