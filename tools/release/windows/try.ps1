# Starts the unpacked Qooked on a Windows computer without a graphics card, as a player does, and keeps what is to be seen.
#
#   tools/release/windows/try.ps1 -Part play|title|mode|window|errors|measure -Zip FILE -Out FOLDER
#
#   play     loads a map, takes a picture, saves, ends by itself; then a second start that has to keep the settings
#   title    a double click without any options, closed with the X of the window
#   mode     ULTRAQOOKED from the menu with real keys: does its song play, does the player hop, does a saved game know the mode?
#   window   sizes and the whole screen with real keys, drawn larger by hand, maximized: does the window get what the settings say?
#   errors   no game data, and no Vulkan: a message has to appear
#   measure  measure.bat in a small window until the first level is in the report, for the others take very long without a card
#
# Made for GitHub's runners: it registers Mesa's software driver for the whole computer, which needs an administrator.
param([string]$Part, [string]$Zip, [string]$Out)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory $Out -Force | Out-Null
$Out = (Resolve-Path $Out).Path
$work = Join-Path $env:RUNNER_TEMP "try"
Expand-Archive $Zip $work
$game = (Get-ChildItem $work -Directory | Select-Object -First 1).FullName
$exe = "$game\qooked.exe"
$home_ = "$env:APPDATA\qooked"
$script:bad = 0
function Wrong($t) { Write-Host "::error::$t"; $script:bad = 1 }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

function Get-Pinned($url, $sha, $to) {
    Invoke-WebRequest $url -OutFile $to -MaximumRetryCount 5 -RetryIntervalSec 10
    $got = (Get-FileHash $to).Hash.ToLower(); if ($got -ne $sha) { throw "$to has checksum $got" }
}
function Desktop($name) {
    $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($i); $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $i.Save("$Out\$name.png"); $g.Dispose(); $i.Dispose()
}
function Start-Game([string[]]$options) {
    # Through the shell, like a double click: no terminal, no output that somebody reads.
    $a = @{ FilePath = $exe; WorkingDirectory = $game; PassThru = $true }
    if ($options) { $a.ArgumentList = $options }
    $p = Start-Process @a; $null = $p.Handle; $p
}
function Ends($p, [int]$seconds, [int]$code, $what) {
    if (!$p.WaitForExit($seconds * 1000)) { Desktop "$what-hangs"; $p.Kill(); Wrong "${what}: still runs after $seconds seconds"; return }
    if ($p.ExitCode -ne $code) { Wrong "${what}: exit code $($p.ExitCode) instead of $code" } else { "${what}: exit code $code" }
}
function Log($what) {
    if (Test-Path "$home_\qooked.log") { Copy-Item "$home_\qooked.log" "$Out\$what.log"; "--- qooked.log of $what"; Get-Content "$home_\qooked.log" -Tail 60; "---" }
    else { Wrong "${what}: there is no qooked.log" }
}

if ($Part -in "mode", "window") {
    Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Win {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr w, ref Point p);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr w, int x, int y, int cx, int cy, bool paint);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w, int how);
    [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint code, uint how);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
}
"@
}
# Presses keys together and lets them go again after some time. The arrows and their neighbours need a mark, or they count as keys of the number pad.
function Key([int[]]$keys, [int]$ms = 80) {
    foreach ($k in $keys) { [Win]::keybd_event($k, [Win]::MapVirtualKey($k, 0), [int]($k -ge 0x21 -and $k -le 0x2E), [UIntPtr]::Zero) }
    Start-Sleep -Milliseconds $ms
    [array]::Reverse($keys)
    foreach ($k in $keys) { [Win]::keybd_event($k, [Win]::MapVirtualKey($k, 0), 2 + [int]($k -ge 0x21 -and $k -le 0x2E), [UIntPtr]::Zero) }
}
# Until the window shows more than black: the first picture takes long without a graphics card.
function Drawn($p, [int]$seconds) {
    for ($i = 0; $i -lt $seconds -and !$p.HasExited; $i++) {
        $p.Refresh(); $r = New-Object Win+Rect; $at = New-Object Win+Point
        $null = [Win]::GetClientRect($p.MainWindowHandle, [ref]$r); $null = [Win]::ClientToScreen($p.MainWindowHandle, [ref]$at)
        if ($r.R -gt 0 -and $r.B -gt 0) {
            $b = New-Object System.Drawing.Bitmap $r.R, $r.B
            $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($at.X, $at.Y, 0, 0, $b.Size); $g.Dispose()
            $light = 0
            for ($x = 4; $x -lt $r.R; $x += 8) { for ($y = 4; $y -lt $r.B; $y += 8) { $c = $b.GetPixel($x, $y); if ($c.R + $c.G + $c.B -gt 60) { $light++ } } }
            $b.Dispose()
            if ($light -gt 50) { Write-Host "ok  the window shows a picture after $i more seconds"; return }
        }
        Start-Sleep 1
    }
    Wrong "the window stays black"
}
# Until a new line of qooked.log has the text; it is then in $said.
$script:seen = 0
function Await($text, [int]$seconds) {
    for ($i = 0; $i -lt $seconds * 5; $i++) {
        $lines = @(Get-Content "$home_\qooked.log" -ErrorAction SilentlyContinue)
        for ($n = $script:seen; $n -lt $lines.Count; $n++) {
            if ($lines[$n] -match $text) { $script:seen = $n + 1; $script:said = $lines[$n]; Write-Host "ok  the log says: $($lines[$n].Trim())"; return $true }
        }
        if ($p.HasExited) { break }
        Start-Sleep -Milliseconds 200
    }
    Wrong "the log never said: $text"; return $false
}

if ($Part -ne "errors") {
    Get-Pinned "https://github.com/pal1000/mesa-dist-win/releases/download/26.3.3/mesa3d-26.3.3-release-msvc.7z" "13e1eac06eae95235d9fc539479e76249aae620073db2a9f3724c25a4d92f48c" "$work\mesa.7z"
    Get-Pinned "https://sdk.lunarg.com/sdk/download/1.4.370.0/windows/VulkanRT-X64-1.4.370.0-Components.zip" "c6da9e9a9cd77302e93fa4d1c5e1bbe7587abad80108d5dbebebe0d9ee9dd82f" "$work\loader.zip"
    7z x "$work\mesa.7z" "-o$work\mesa" -y | Out-Null; Expand-Archive "$work\loader.zip" "$work\loader"
    Copy-Item (Get-ChildItem "$work\loader" -Recurse -Filter vulkan-1.dll | Where-Object FullName -match "x64" | Select-Object -First 1).FullName $game
    New-Item -Path HKLM:\SOFTWARE\Khronos\Vulkan\Drivers -Force | Out-Null
    New-ItemProperty -Path HKLM:\SOFTWARE\Khronos\Vulkan\Drivers -Name "$work\mesa\x64\lvp_icd.x86_64.json" -Value 0 -PropertyType DWord -Force | Out-Null
    $env:SDL_AUDIO_DRIVER = "dummy"
}
"vulkan-1.dll of the system: $(Test-Path C:\Windows\System32\vulkan-1.dll)"

if ($Part -eq "play") {
    # `quit` asks first, unless the console is open. A script for the console: some pictures until the map is there and drawn, then what a player would type.
    New-Item -ItemType Directory "$home_\id1" -Force | Out-Null
    $w = "wait;" * 20
    Set-Content "$home_\id1\autoexec.cfg" "alias w20 `"$w`"`nalias show `"w20;w20;w20;screenshot;wait;wait;impulse 1;w20;w20;screenshot;wait;wait;save try;wait;wait;sensitivity 7;toggleconsole;wait;quit`""
    $p = Start-Game -options "-window", "-width", "320", "-height", "200", "-condebug", "+r_quality", "0", "+map", "lq_e1m1", "+show"
    foreach ($s in 10, 30) { Start-Sleep $s; if (!$p.HasExited) { Desktop "play-$s" } }
    Ends $p 150 0 "play"
    Log "play"
    Get-ChildItem $home_ -Recurse -File | Format-Table FullName, Length -AutoSize | Out-String -Width 200
    Copy-Item "$home_\id1\*" $Out -Recurse
    foreach ($f in "config.cfg", "try.sav", "qooked0000.png", "qooked0001.png") { if (!(Test-Path "$home_\id1\$f")) { Wrong "play: there is no $f" } }
    # The second time: files are replaced, the settings are still there.
    Set-Content "$home_\id1\autoexec.cfg" "alias show `"wait;wait;crosshair 0;toggleconsole;wait;quit`""
    Ends (Start-Game -options "-window", "-width", "320", "-height", "200", "+map", "lq_e1m1", "+show") 90 0 "again"
    Log "again"
    if (!(Select-String -Quiet 'sensitivity "7"' "$home_\id1\config.cfg")) { Wrong "again: the settings were lost" }
    if (!(Test-Path "$home_\qooked.previous.log")) { Wrong "again: there is no qooked.previous.log" }
    if (Get-ChildItem $home_ -Recurse -Filter *.new) { Wrong "again: a file could not be replaced" }
}
if ($Part -eq "title") {
    $p = Start-Game
    foreach ($s in 15, 25, 30) { Start-Sleep $s; if (!$p.HasExited) { $p.Refresh(); "after $s more seconds: '$($p.MainWindowTitle)', answers: $($p.Responding), $([int]($p.PeakWorkingSet64 / 1MB)) MB"; Desktop "title-$s" } }
    if ($p.HasExited) { Wrong "title: it ended by itself with $($p.ExitCode)" } else { $null = $p.CloseMainWindow(); Ends $p 60 0 "title" }
    Log "title"
}
if ($Part -eq "mode") {
    # The game writes its sound into a file. Without effects there is nothing but the song in it.
    $env:SDL_AUDIO_DRIVER = "disk"; $env:SDL_AUDIO_DISK_OUTPUT_FILE = "$work\sound.raw"
    New-Item -ItemType Directory "$home_\id1" -Force | Out-Null
    Set-Content "$home_\id1\config.cfg" "r_quality `"0`"`nvid_vsync `"0`"`nvolume `"0`"`nbgmvolume `"1`""
    $ESC, $ENTER, $SPACE, $DOWN, $W, $F6 = 0x1B, 0x0D, 0x20, 0x28, 0x57, 0x75
    $p = Start-Game -options "-window", "-width", "320", "-height", "200"
    $null = Await "Using protocol" 90
    Drawn $p 90
    $null = [Win]::SetForegroundWindow($p.MainWindowHandle); Start-Sleep 1
    Key $ESC; Start-Sleep 1; Key $ENTER; Start-Sleep 1; Desktop "mode-1-solo"
    Key $DOWN; Start-Sleep 1; Desktop "mode-2-ultraqooked"; Key $ENTER
    $null = Await "Using protocol" 90
    $null = Await "^ULTRAQOOKED *$" 60
    # Hopping through the hall. The first picture of a map takes long without a graphics card.
    Start-Sleep 10; Desktop "mode-3-start"
    Key $W 1500; Desktop "mode-4-runs"; Key $W, $SPACE 6000; Desktop "mode-5-hopped"
    for ($i = 0; $i -lt 20; $i++) { Key $F6; if (!(Await "Saving game to .*quick|^Can.t save" 30) -or $script:said -match "^Saving") { break }; Start-Sleep 1 }
    $null = Await "^done" 30
    Start-Sleep 3; $null = $p.CloseMainWindow(); Ends $p 60 0 "mode"
    Log "mode"
    $file = Get-ChildItem "$home_\id1" -Filter *.sav -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 1
    $sav = if ($file) { Get-Content $file.FullName }
    if ($sav -and $sav[1] -match "^UQ_" -and $sav[-1] -eq "//ultraqooked 1") { "ok  the saved game knows its mode" } else { Wrong "mode: the saved game does not say ULTRAQOOKED" }
    if ($file) { Copy-Item $file.FullName $Out }
    $bytes = [System.IO.File]::ReadAllBytes("$work\sound.raw"); $n = [int][Math]::Floor($bytes.Length / 4)
    $x = New-Object single[] $n; [Buffer]::BlockCopy($bytes, 0, $x, 0, $n * 4)
    $peak = 0.0; $loud = 0; $all = [int]($n / 4800)
    for ($i = 0; $i + 4800 -le $n; $i += 4800) {
        $m = 0.0; for ($j = $i; $j -lt $i + 4800; $j += 32) { $v = [Math]::Abs($x[$j]); if ($v -gt $m) { $m = $v } }
        if ($m -gt 0.003) { $loud++ }; if ($m -gt $peak) { $peak = $m }
    }
    $text = "sound: {0:f1} s, peak {1:f2}, heard in {2} of {3} twentieths of a second" -f ($n / 96000), $peak, $loud, $all
    if ($peak -gt 0.1 -and $peak -le 1.0 -and $loud -gt 200) { "ok  $text" } else { Wrong "mode: $text" }
}
if ($Part -eq "window") {
    # What "Apply" in the menu does, on keys. F2 writes the settings into the log.
    New-Item -ItemType Directory "$home_\id1" -Force | Out-Null
    $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    Set-Content "$home_\id1\autoexec.cfg" @"
bind F2 "vid_width; vid_height; vid_fullscreen"
bind F3 "vid_width 640; vid_height 480; vid_fullscreen 0; vid_restart"
bind F4 "vid_fullscreen 1; vid_restart"
bind F5 "vid_width 800; vid_height 500; vid_fullscreen 1; vid_restart"
bind F6 "vid_width 480; vid_height 270; vid_fullscreen 0; vid_restart"
bind F7 "vid_width $($screen.Width); vid_height $($screen.Height); vid_fullscreen 0; vid_restart"
"@
    $p = Start-Game -options "-window", "-width", "480", "-height", "270", "+r_quality", "0", "+map", "lqdm1"
    for ($s = 0; $s -lt 90 -and !$p.HasExited; $s++) { Start-Sleep 1; $p.Refresh(); if ((Get-Content "$home_\qooked.log" -Raw -ErrorAction SilentlyContinue) -match "Using protocol") { break } }
    Start-Sleep 3; $p.Refresh(); $w = $p.MainWindowHandle
    "the window is there after $s seconds: '$($p.MainWindowTitle)', the screen has $($screen.Width)x$($screen.Height)"
    $null = [Win]::SetForegroundWindow($w)
    function Size { $r = New-Object Win+Rect; $null = [Win]::GetClientRect($w, [ref]$r); "$($r.R)x$($r.B)" }
    function Said { @(Get-Content "$home_\qooked.log" | Select-String '^"vid_(width|height|fullscreen)" is "(\d+)"' | ForEach-Object { $_.Matches[0].Groups[2].Value }) }
    function Settings { $n = (Said).Count; Key 0x71; for ($i = 0; $i -lt 100 -and (Said).Count -lt $n + 3; $i++) { Start-Sleep -Milliseconds 100 }; (Said | Select-Object -Last 3) -join " " }
    # Up to 20 seconds for the size, and once more 2 seconds later: a size that comes and goes is wrong too.
    $script:step = 0
    function Want($size, $settings, $what) {
        $t = Get-Date
        for ($i = 0; $i -lt 200 -and (Size) -ne $size; $i++) { Start-Sleep -Milliseconds 100 }
        $ms = [int]((Get-Date) - $t).TotalMilliseconds
        Start-Sleep 2; $got = Size; $has = Settings
        $script:step++; Desktop ("window-{0:d2}" -f $script:step)
        $text = "${what}: $got after $ms ms, settings $has"
        if ($got -ne $size -or $has -ne $settings) { Wrong "$text, instead of $size and $settings" } else { "ok  $text" }
    }
    # The first picture of a map takes long without a graphics card. Ask until the game answers.
    for ($i = 0; $i -lt 90 -and (Said).Count -eq 0; $i++) { Key 0x71; Start-Sleep 1 }
    Start-Sleep 2
    $F3, $F4, $F5, $F6, $F7, $ALT, $ENTER = 0x72, 0x73, 0x74, 0x75, 0x76, 0x12, 0x0D
    $all = "$($screen.Width)x$($screen.Height)"
    Want "480x270" "480 270 0" "start"
    Key $F3; Want "640x480" "640 480 0" "another size"
    Key $F4; Want $all "640 480 1" "the whole screen"
    Key $F6; Want "480x270" "480 270 0" "from the whole screen to another size"
    Key $F5; Want $all "800 500 1" "a size and the whole screen together"
    Key $ALT, $ENTER; Want "800x500" "800 500 0" "back to the window with Alt+Enter"
    Key $ALT, $ENTER; Want $all "800 500 1" "Alt+Enter"
    Key $ALT, $ENTER; Want "800x500" "800 500 0" "and back"
    $null = [Win]::MoveWindow($w, 40, 40, 700, 520, $true); Start-Sleep 1; $drawn = Size
    Want $drawn "$($drawn.Replace('x', ' ')) 0" "drawn to another size by hand"
    Key $F6; Want "480x270" "480 270 0" "another size after that"
    # As large as the screen: there is no room for the title bar, so Windows makes the window smaller. What is done to it by hand right after that counts.
    Key $F7
    for ($i = 0; $i -lt 200 -and (Size) -eq "480x270"; $i++) { Start-Sleep -Milliseconds 50 }
    Start-Sleep -Milliseconds 200; "as large as the screen ($all): $(Size)"
    $null = [Win]::MoveWindow($w, 40, 40, 620, 460, $true); Start-Sleep -Milliseconds 100; $drawn = Size
    Want $drawn "$($drawn.Replace('x', ' ')) 0" "drawn by hand right after that"
    Get-Content "$home_\qooked.log" | Select-String "The desktop keeps the window"
    $null = [Win]::ShowWindow($w, 3); Start-Sleep 2; "maximized: $(Size)"
    Key $F3; Want "640x480" "640 480 0" "from maximized to another size"
    $null = $p.CloseMainWindow(); Ends $p 60 0 "window"
    Log "window"
    foreach ($t in 'vid_width "640"', 'vid_height "480"', 'vid_fullscreen "0"') { if (!(Select-String -Quiet $t "$home_\id1\config.cfg")) { Wrong "window: config.cfg does not say $t" } }
}
if ($Part -eq "measure") {
    $report = "$home_\id1\measure\report.txt"
    $bat = Start-Process "$game\measure.bat" -ArgumentList "-window", "-width", "320", "-height", "200" -PassThru; $null = $bat.Handle
    for ($s = 0; $s -lt 300 -and !(Test-Path $report) -and !$bat.HasExited; $s += 2) { Start-Sleep 2 }
    "the first report after $s seconds"
    Desktop "measure"
    Get-Process qooked -ErrorAction SilentlyContinue | ForEach-Object { $null = $_.CloseMainWindow() }
    if (!$bat.WaitForExit(60000)) { Desktop "measure-hangs"; Wrong "measure: measure.bat does not end" }
    Start-Sleep 3; Desktop "measure-folder"
    Log "measure"
    foreach ($f in "report.txt", "qooked.log") { if (!(Test-Path "$home_\id1\measure\$f")) { Wrong "measure: there is no $f in the folder" } }
    if (Test-Path $report) { Get-Content $report }
    Get-ChildItem "$home_\id1\measure" -ErrorAction SilentlyContinue | Format-Table Name, Length
    Copy-Item "$home_\id1\measure" $Out -Recurse -ErrorAction SilentlyContinue
}
if ($Part -eq "errors") {
    function Message($what, $code, [string[]]$options) {
        $p = Start-Game -options $options
        Start-Sleep 12; $p.Refresh(); Desktop $what
        if ($p.HasExited) { Wrong "${what}: no message, exit code $($p.ExitCode)"; Log $what; return }
        "${what}: window '$($p.MainWindowTitle)'"
        $null = $p.CloseMainWindow(); Ends $p 15 $code $what; Log $what
    }
    Message "no-data" 3 @("-basedir", "C:\nothing")
    Message "wrong-option" 2 @("-hepl")
    Message "no-vulkan" 1 @("-window")
}
exit $script:bad
