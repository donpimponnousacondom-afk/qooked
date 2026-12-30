@echo off
rem Finds out which part of the chainsaw a graphics card cannot stand. Everything stays in this folder.
setlocal
cd /d "%~dp0"
title Qooked: testing the chainsaw
if not exist debug mkdir debug
del /q debug\*.* 2>nul
if exist qooked-debug.zip del qooked-debug.zip
echo.
echo   The game now starts nine times by itself, for about ten seconds each.
echo   Please leave it alone until this window says that it is done.
echo   If the screen flickers or goes black for a while: that is the fault we are looking for. Just wait.
echo.
ver > debug\computer.txt
powershell -NoProfile -Command "Get-CimInstance Win32_VideoController | Format-List Name,DriverVersion,DriverDate,AdapterRAM,VideoProcessor; Get-CimInstance Win32_ComputerSystem | Format-List TotalPhysicalMemory; Get-CimInstance Win32_Processor | Format-List Name" >> debug\computer.txt 2>&1
if not defined TESTS set TESTS=1 2 3 4 5 6 7 8 9
for %%n in (%TESTS%) do call :one %%n
powershell -NoProfile -Command "Get-WinEvent -FilterHashtable @{LogName='System'; StartTime=(Get-Date).AddHours(-3)} -ErrorAction SilentlyContinue | Where-Object { $_.ProviderName -match 'Display|amd|dxg|WHEA' } | Format-List TimeCreated,ProviderName,Id,Message | Out-File -Encoding utf8 debug\windows-events.txt; Compress-Archive -Path debug\* -DestinationPath qooked-debug.zip -Force"
echo.
if exist qooked-debug.zip (echo   Done. Please send the file  qooked-debug.zip  from this folder.) else (echo   Done, but the zip was not made. Please send the folder  debug  instead.)
echo.
if defined CI exit /b 0
explorer /select,"%~dp0qooked-debug.zip"
pause
exit /b 0

:one
echo   Test %1 of 9
echo %time% test %1 begins >> debug\order.txt
set "QOOKED_TRAIL=debug\test%1.txt"
start "" /wait qooked.exe -window -width 1496 -height 875 +exec saw%1.cfg
echo %time% test %1 ends with code %errorlevel% >> debug\order.txt
if exist player\qooked\qooked.log copy /y player\qooked\qooked.log debug\test%1-game.txt >nul
for %%p in (player\qooked\id1\qooked*.png) do move /y "%%p" "debug\test%1.png" >nul
ping -n 4 127.0.0.1 >nul
goto :eof
