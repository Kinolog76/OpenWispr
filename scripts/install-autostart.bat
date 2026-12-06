@echo off
REM Add OpenWispr.exe to Windows startup (per-user Registry Run key).
cd /d "%~dp0.."
set "EXE=%CD%\target\release\OpenWispr.exe"
if not exist "%EXE%" set "EXE=%CD%\dist\OpenWispr\OpenWispr.exe"
if not exist "%EXE%" (
    echo Build OpenWispr first with scripts\build.bat
    pause
    exit /b 1
)
reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v "OpenWispr" /t REG_SZ /d "\"%EXE%\"" /f >nul
echo Done. OpenWispr will start with Windows: %EXE%
pause
