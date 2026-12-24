@echo off
setlocal
powershell.exe -NoProfile -File "%~dp0Show-ProjectLoad.ps1" -Devices
echo.
pause
