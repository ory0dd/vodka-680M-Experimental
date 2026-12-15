@echo off
cd /d "%~dp0"
vodka-gpu-probe.exe
echo.
echo Listo. El informe quedo en vodka-gpu-probe-report.txt en esta carpeta.
pause
