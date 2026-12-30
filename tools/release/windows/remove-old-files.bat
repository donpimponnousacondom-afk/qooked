@echo off
rem Deletes what versions of Qooked up to 0.3.0 alpha 10 left outside of their own folder: settings, saved games, pictures and logs in
rem %APPDATA%\qooked. It shows them first, and asks.
rem This version writes only into the folder that it lies in. At its first start it copies your files from the old folder, so start it
rem once before you run this.
setlocal DisableDelayedExpansion
set "here=%~dp0"
set "old=%APPDATA%\qooked"
if not exist "%old%\" (
  echo Older versions of Qooked have left nothing on this computer.
  pause
  exit /b 0
)
setlocal EnableDelayedExpansion
if not "!here:%old%\=!"=="!here!" (
  echo But this version lies in "%old%" too. Move it to another place first.
  pause
  exit /b 1
)
endlocal
echo Older versions of Qooked have left this:
dir /a /s "%old%"
echo.
set "copied=yes"
if not exist "%here%player\id1\" set "copied="
if exist "%here%player\old-files-unfinished.txt" set "copied="
if not defined copied (
  echo WAIT: this version has not copied your settings and saved games yet.
  echo Start qooked.exe once, then run this again.
  echo.
)
for /f "delims=" %%d in ('dir /b /ad "%old%"') do call :mod "%%d"
echo Delete "%old%" with everything in it, for good?
set "answer="
set /p "answer=Type yes to do it: "
setlocal EnableDelayedExpansion
if /i not "!answer!"=="yes" (
  echo Nothing was deleted.
  pause
  exit /b 1
)
endlocal
rd /s /q "%old%"
if exist "%old%\" (
  echo Something is still there. Perhaps an older version of Qooked is running, or a file is open. Close it and try again.
  pause
  exit /b 1
)
echo Done. What is left of Qooked lies in "%here%".
pause
exit /b 0

:mod
if /i "%~1"=="id1" goto :eof
set "files="
for %%f in (progs.dat pak0.pak maps) do if exist "%old%\%~1\%%f" set "files=yes"
if not defined files goto :eof
echo The mod "%~1" lies there. To go on playing it, move its folder into "%here%player" first.
echo.
