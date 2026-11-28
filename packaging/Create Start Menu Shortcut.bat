@echo off
setlocal
title Omnivectors - Start Menu Setup

echo.
echo === OMNIVECTORS ===
echo A little universe of everything.
echo.
echo This creates a Start Menu shortcut to this folder.
echo Move Omnivectors to its permanent location first.
echo.
choice /C YN /M "Create Start Menu shortcut"

if errorlevel 2 exit /b 0

set "OMNI_DIR=%~dp0"

if not exist "%OMNI_DIR%Omnivectors.exe" (
    echo [ERROR] Omnivectors.exe not found.
    pause
    exit /b 1
)

powershell.exe -NoProfile -Command ^
 "$ErrorActionPreference = 'Stop';" ^
 "$exe = Join-Path $env:OMNI_DIR 'Omnivectors.exe';" ^
 "$menu = [Environment]::GetFolderPath('Programs');" ^
 "$shell = New-Object -ComObject WScript.Shell;" ^
 "$link = $shell.CreateShortcut((Join-Path $menu 'Omnivectors.lnk'));" ^
 "$link.TargetPath = $exe;" ^
 "$link.WorkingDirectory = $env:OMNI_DIR;" ^
 "$link.IconLocation = $exe + ',0';" ^
 "$link.Description = 'A little universe of everything.';" ^
 "$link.Save()"

if errorlevel 1 (
    echo [ERROR] Shortcut creation failed.
    pause
    exit /b 1
)

echo.
echo [PASS] Start Menu shortcut created.
echo Search for Omnivectors in Windows.
echo.
pause
