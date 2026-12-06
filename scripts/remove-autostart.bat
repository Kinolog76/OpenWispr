@echo off
REM Remove OpenWispr from Windows startup.
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v "OpenWispr" /f >nul 2>&1
powershell -NoProfile -ExecutionPolicy Bypass -Command "$lnk=Join-Path ([Environment]::GetFolderPath('Startup')) 'OpenWispr.lnk'; if (Test-Path $lnk) { Remove-Item $lnk -Force }"
echo Removed OpenWispr from startup.
pause
