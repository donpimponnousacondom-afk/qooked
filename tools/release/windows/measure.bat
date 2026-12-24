@echo off
rem Plays a demo at all five levels of quality on your graphics card, measures every step of the renderer and takes a few pictures.
rem It takes about three minutes. Leave the window in front meanwhile; Alt+F4 stops it.
rem Options for qooked.exe may follow, for example:  measure.bat -width 1920 -height 1080
cd /d "%~dp0"
set "home=%APPDATA%\qooked"
set "out=%home%\id1\measure"
if exist "%out%\report.txt" del "%out%\report.txt"
start "" /wait qooked.exe --measure -fullscreen %*
if exist "%home%\qooked.log" if exist "%out%" copy /y "%home%\qooked.log" "%out%\" >nul
if exist "%out%\report.txt" (
  start "" "%out%"
) else (
  echo Nothing was measured. %home%\qooked.log tells why.
  pause
)
