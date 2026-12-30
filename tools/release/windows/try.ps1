# Starts the unpacked Qooked on a computer with Windows, as a player does, and keeps what is to be seen. For somebody who has such a computer:
# nothing runs this by itself. tools/windows/try.sh does a part of it on Linux, with Wine.
#
#   tools\release\windows\try.ps1 -Part play|title|mode|net|join|server|window|errors|measure -Zip FILE -Out FOLDER [-Player FILE] [-Software]
#
#   play     loads a map, takes a picture, saves, ends by itself; then a second start that has to keep the settings
#   title    a double click without any options, closed with the X of the window
#   mode     ULTRAQOOKED from the menu with real keys: does its song play, does the player hop, does a saved game know the mode?
#   net      two games side by side: one lets others join from the menu, the other finds it there
#   join     the same with a server, twice; then a game goes on with its window minimized, until its player signs out of Windows
#   server   that server (-dedicated): its window, its log, commands and text from and to files, its pace, and the ways to end it
#   window   sizes and the whole screen with real keys, drawn larger by hand, maximized: does the window get what the settings say?
#   errors   no game data, and no Vulkan: a message has to appear
#   measure  measure.bat in a small window until the first level is in the report, for the others take very long without a card
#
# -Player is app/src/mp.blood, a player without a window, who comes in a second. Only `net`, `join` and `server` need it. On Linux
# `tools/windows/build.sh qooked.mp.main dist/mp.exe` builds it.
# -Software draws with the processor, for a computer without a graphics card: it fetches Mesa's driver and the Vulkan loader. Not in a terminal of
# an administrator, for there Vulkan does not listen to VK_DRIVER_FILES. `server` needs such a terminal, because it gives the computer two more addresses.
#
# It needs PowerShell 7, and 7-Zip for -Software. The game is unpacked into FOLDER\work. Keep your hands off the keyboard and the mouse meanwhile.
# It plays with your settings and your saved games, if there are any, and changes them: copy them first.
param([ValidateSet("play", "title", "mode", "net", "join", "server", "window", "errors", "measure")][string]$Part, [string]$Zip, [string]$Out, [string]$Player, [switch]$Software)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory $Out -Force | Out-Null
$Out = (Resolve-Path $Out).Path
$work = "$Out\work"
$tools = "$Out\tools"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
# What comes from others is fetched, checked and unpacked while the zip is.
$fetch = if ($Software -and $Part -notin "errors", "server") {
    @("mesa", "https://github.com/pal1000/mesa-dist-win/releases/download/26.3.3/mesa3d-26.3.3-release-msvc.7z", "13e1eac06eae95235d9fc539479e76249aae620073db2a9f3724c25a4d92f48c", "x64\vulkan_lvp.dll", "x64\lvp_icd.x86_64.json"),
    @("loader", "https://sdk.lunarg.com/sdk/download/1.4.370.0/windows/VulkanRT-X64-1.4.370.0-Components.zip", "c6da9e9a9cd77302e93fa4d1c5e1bbe7587abad80108d5dbebebe0d9ee9dd82f", "*") |
        ForEach-Object -AsJob -Parallel {
            $ErrorActionPreference = "Stop"; $name, $url, $sha, $files = $_; $to = "$using:tools\$name"
            New-Item -ItemType Directory $to -Force | Out-Null
            Invoke-WebRequest $url -OutFile "$to\download" -MaximumRetryCount 5 -RetryIntervalSec 10
            $got = (Get-FileHash "$to\download").Hash.ToLower(); if ($got -ne $sha) { throw "$url has checksum $got" }
            7z x "$to\download" "-o$to" -y $files | Out-Null; if ($LASTEXITCODE) { throw "$url cannot be unpacked" }
        }
}
Expand-Archive $Zip $work
$game = (Get-ChildItem $work -Directory | Select-Object -First 1).FullName
$exe = "$game\qooked.exe"
$home_ = "$env:APPDATA\qooked"
$script:bad = 0
function Wrong($t) { Write-Host "WRONG: $t" -ForegroundColor Red; $script:bad = 1 }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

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

if ($Part -in "mode", "net", "join", "server", "window") {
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
    [DllImport("user32.dll")] public static extern short VkKeyScanW(char letter);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint process);
    [DllImport("user32.dll")] static extern bool AttachThreadInput(uint a, uint b, bool on);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    delegate bool Each(IntPtr w, IntPtr extra);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr extra);
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr w, uint what, IntPtr a, IntPtr b, uint how, uint ms, out IntPtr answer);
    // Only the program in front may give that place away, so this one counts as a part of it for a moment.
    public static void ToFront(IntPtr w) {
        uint process, me = GetCurrentThreadId(), other = GetWindowThreadProcessId(GetForegroundWindow(), out process);
        bool tied = AttachThreadInput(me, other, true);
        SetForegroundWindow(w);
        if (tied) AttachThreadInput(me, other, false);
    }
    // Tells the windows of a program that somebody signs out, first as a question, then for good. Windows ends a program as soon as all of
    // them have answered, and so long this waits.
    public static void SignOut(uint program) {
        foreach (uint what in new uint[] { 0x11, 0x16 })
            EnumWindows(delegate(IntPtr w, IntPtr extra) {
                uint of; IntPtr answer; GetWindowThreadProcessId(w, out of);
                if (of == program) SendMessageTimeoutW(w, what, (IntPtr)(what == 0x16 ? 1 : 0), IntPtr.Zero, 0, 5000, out answer);
                return true;
            }, IntPtr.Zero);
    }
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
# A program that runs, with the file that it writes to.
function Running($name, $p, $log) { [PSCustomObject]@{ Name = $name; P = $p; Log = $log; Seen = 0 } }
# Until a new line of its log has the text; it is then in $said.
function Await($g, $text, [int]$seconds) {
    for ($i = 0; $i -lt $seconds * 5; $i++) {
        $over = $g.P.HasExited
        $lines = @(Get-Content $g.Log -ErrorAction SilentlyContinue)
        for ($n = $g.Seen; $n -lt $lines.Count; $n++) {
            if ($lines[$n] -match $text) { $g.Seen = $n + 1; $script:said = $lines[$n]; Write-Host "ok  $($g.Name) says: $($lines[$n].Trim())"; return $true }
        }
        if ($over) { break }
        Start-Sleep -Milliseconds 200
    }
    Wrong "$($g.Name) never said: $text"; return $false
}
if ($Part -in "net", "join", "server") {
    # The player's program needs the same library as the game.
    Copy-Item $Player, "$game\SDL3.dll" $work
    $mp = Join-Path $work (Split-Path $Player -Leaf)
}
# Programs that run at the same time would share qooked.log, so each gets an output of its own.
function Start-Beside($name, $file, [string[]]$options) {
    $p = Start-Process $file -WorkingDirectory $game -ArgumentList $options -PassThru -RedirectStandardOutput "$Out\$name.txt" -RedirectStandardError "$Out\$name.errors.txt"
    $null = $p.Handle; Running $name $p "$Out\$name.txt"
}
# Without this player the rest has nothing to say.
function Stuck($g) { Desktop "stuck"; throw "$($g.Name) does not get into the game" }
# A player without a window joins the server on this computer and runs to and fro, sideways: straight ahead of the places where players begin
# on the map `start` is its exit. He writes down what he hears of the server, and ends when it says goodbye.
function Start-Player($name, $to = "127.0.0.1", [int]$seconds = 600) {
    Set-Content "$work\runs.txt" (0..1500 | ForEach-Object { "$($_ * 4 / 10) $(@("-moveright;+moveleft", "-moveleft;+moveright")[$_ % 2])" })
    $g = Start-Beside $name $mp @("-basedir", "`"$game`"", "-report", "`"$Out\$name.report`"", "-script", "`"$work\runs.txt`"", "-time", "$seconds", "-once", "+name", $name, "+connect", $to)
    if (!(Await $g "Using protocol 999" 30)) { Stuck $g }; $g
}
# A number of his report.
function Number($hex) { [BitConverter]::Int32BitsToSingle([Convert]::ToInt32($hex, 16)) }
# The times between the messages that he got, in ms by the clock of the server. A line "C" of his report is one, with its time. That clock
# begins anew with every map.
function Gaps($g) {
    $t = @(Get-Content "$Out\$($g.Name).report" | Where-Object { $_ -match "^C \w{8} " } | ForEach-Object { Number $_.Substring(2, 8) })
    for ($i = 1; $i -lt $t.Count; $i++) { if ($t[$i] -gt $t[$i - 1]) { 1000 * ($t[$i] - $t[$i - 1]) } }
}
# Whether he saw player number $n run as in ULTRAQOOKED, at 480 units a second. In a normal game it is never more than 320.
# A line says "E time number model frame skin effects colormap x y z". More than 1000 is no running: he began anew somewhere else.
function Sees($g, $n) {
    $at = @(Get-Content "$Out\$($g.Name).report" | Where-Object { $_ -match "^E \w+ $n " } | ForEach-Object { $w = $_ -split " "; [PSCustomObject]@{ T = Number $w[1]; X = Number $w[8]; Y = Number $w[9] } })
    $moved = 0; $fast = 0
    for ($i = 1; $i -lt $at.Count; $i++) {
        $a, $b = $at[($i - 1), $i]; if ($b.T -le $a.T) { continue }
        $speed = [Math]::Sqrt([Math]::Pow($b.X - $a.X, 2) + [Math]::Pow($b.Y - $a.Y, 2)) / ($b.T - $a.T)
        $moved += [int]($speed -gt 0); $fast += [int]($speed -gt 400 -and $speed -lt 1000)
    }
    $text = "$($g.Name) saw player $n in motion in $moved messages, in $fast faster than in a normal game"
    if ($fast -ge 3) { Write-Host "ok  $text" } else { Wrong $text }
}
# A server from a .bat file with this line, after a double click. There is no other Qooked at that time. Each has a file of its own, for the
# window of the server before may still read its file.
$script:bats = 0
function Start-Bat($line) {
    $script:bats++; $bat = "$game\server-$script:bats.bat"
    Set-Content $bat $line; Start-Process $bat -WorkingDirectory $game; $p = $null
    for ($i = 0; $i -lt 150 -and !$p; $i++) { Start-Sleep -Milliseconds 200; $p = Get-Process qooked -ErrorAction SilentlyContinue }
    if (!$p) { throw "$bat starts nothing: $line" }
    $null = $p.Handle; Running "the server" $p "$home_\server.log"
}
# A server as a shortcut starts it, with nothing but a window of its own.
function Start-Server {
    $g = Running "the server" (Start-Game -options "-dedicated", "8", "+ultraqooked", "1", "+map", "lqdm1") "$home_\server.log"
    Answers "lqdm1 0/8" 60; $g
}
# Asks the server on this computer, as the search of the game does, until it says what is wanted: map, players, places.
function Answers($want, [int]$seconds) {
    $ask = [byte[]](0x80, 0, 0, 12, 2) + [Text.Encoding]::ASCII.GetBytes("QUAKE`0") + [byte[]](3)
    $from = New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any), 0
    $end = (Get-Date).AddSeconds($seconds)
    do {
        $has = "nothing"; $u = New-Object System.Net.Sockets.UdpClient 0; $u.Client.ReceiveTimeout = 500
        try {
            $null = $u.Send($ask, $ask.Length, "127.0.0.1", 26000); $b = $u.Receive([ref]$from)
            # Address, name and map, each with a 0 at its end, one byte for the players and one for the places.
            $words = [Text.Encoding]::ASCII.GetString($b, 5, $b.Length - 5) -split "`0", 4
            $has = "$($words[2]) $([int]$words[3][0])/$([int]$words[3][1])"
        } catch { }
        $u.Close(); if ($has -ne $want) { Start-Sleep -Milliseconds 200 }
    } while ($has -ne $want -and (Get-Date) -lt $end)
    if ($has -eq $want) { Write-Host "ok  the server answers: $has" } else { Wrong "the server answers $has instead of $want" }
}
# Until a window is in front. No key goes out before that: the window that is there may be the one in which this script runs.
function Front($p) {
    for ($i = 0; $i -lt 100 -and !$p.HasExited; $i++) {
        $p.Refresh(); $w = $p.MainWindowHandle
        if ($w -ne [IntPtr]::Zero -and [Win]::GetForegroundWindow() -eq $w) { return $true }
        [Win]::ToFront($w); Start-Sleep -Milliseconds 100
    }
    Wrong "the window '$($p.MainWindowTitle)' does not come to the front"; return $false
}
# Types a line in the window of a server.
function Enter-Line($g, $text) {
    if (!(Front $g.P)) { return }
    foreach ($c in $text.ToCharArray()) { $k = [Win]::VkKeyScanW($c); $key = $k -band 0xff; if ($k -band 0x100) { Key 0x10, $key 20 } else { Key $key 20 } }
    Key 0x0D 20
}

if ($fetch) {
    Receive-Job $fetch -Wait; if ($fetch.State -ne "Completed") { throw "Mesa or the loader of Vulkan is not there" }
    Copy-Item (Get-ChildItem "$tools\loader" -Recurse -Filter vulkan-1.dll | Where-Object FullName -match "x64" | Select-Object -First 1).FullName $game
    $env:VK_DRIVER_FILES = "$tools\mesa\x64\lvp_icd.x86_64.json"
    $env:SDL_AUDIO_DRIVER = "dummy"
}
"vulkan-1.dll of the system: $(Test-Path C:\Windows\System32\vulkan-1.dll)"

if ($Part -eq "play") {
    # `quit` asks first, unless the console is open. A script for the console: some pictures until the map is there and drawn, then what a player would type.
    New-Item -ItemType Directory "$home_\id1" -Force | Out-Null
    $w = "wait;" * 20
    Set-Content "$home_\id1\autoexec.cfg" "alias w20 `"$w`"`nalias show `"w20;w20;w20;screenshot;wait;wait;impulse 1;w20;w20;screenshot;wait;wait;save try;wait;wait;sensitivity 7;toggleconsole;wait;quit`""
    $p = Start-Game -options "-window", "-width", "320", "-height", "200", "-condebug", "+r_quality", "0", "+map", "lq_e1m1", "+show"
    foreach ($s in 10, 30) { if (!$p.WaitForExit($s * 1000)) { Desktop "play-$s" } }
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
    $g = Running "the log" $p "$home_\qooked.log"
    $null = Await $g "Using protocol" 90
    Drawn $p 90
    $null = [Win]::SetForegroundWindow($p.MainWindowHandle); Start-Sleep 1
    Key $ESC; Start-Sleep 1; Key $ENTER; Start-Sleep 1; Desktop "mode-1-solo"
    Key $DOWN; Start-Sleep 1; Desktop "mode-2-ultraqooked"; Key $ENTER
    $null = Await $g "Using protocol" 90
    $null = Await $g "^ULTRAQOOKED *$" 60
    # Hopping through the hall. The first picture of a map takes long without a graphics card.
    Start-Sleep 10; Desktop "mode-3-start"
    Key $W 1500; Desktop "mode-4-runs"; Key $W, $SPACE 6000; Desktop "mode-5-hopped"
    for ($i = 0; $i -lt 20; $i++) { Key $F6; if (!(Await $g "Saving game to .*quick|^Can.t save" 30) -or $script:said -match "^Saving") { break }; Start-Sleep 1 }
    $null = Await $g "^done" 30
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
if ($Part -in "net", "join") {
    New-Item -ItemType Directory "$home_\id1" -Force | Out-Null
    Set-Content "$home_\id1\config.cfg" "r_quality `"0`"`nvid_vsync `"0`""
    Set-Content "$home_\id1\autoexec.cfg" @"
bind F2 "entities"
bind F4 "changelevel start"
bind F6 "disconnect"
bind F7 "connect 127.0.0.1"
bind F8 "echo tick"
bind F9 "disconnect; maxplayers 4; ultraqooked 1; map lqdm1"
"@
    $ESC, $ENTER, $FIRST, $LEFT, $UP, $RIGHT, $DOWN, $ASIDE, $BACK, $F2, $F4, $F6, $F7, $F8, $F9 = 0x1B, 0x0D, 0x24, 0x25, 0x26, 0x27, 0x28, 0x44, 0x41, 0x71, 0x73, 0x75, 0x76, 0x77, 0x78
    function Lines($g, $text) { @(Select-String $text $g.Log).Count }
    # Presses keys one after the other. After each the game has to say "tick", so none is lost while a picture takes long.
    function Keys($g, [int[]]$keys) {
        foreach ($k in $keys) {
            if (!(Front $g.P)) { return }
            $n = Lines $g "^tick"; Key $k; Key $F8
            for ($i = 0; $i -lt 600 -and (Lines $g "^tick") -eq $n -and !$g.P.HasExited; $i++) { Start-Sleep -Milliseconds 100 }
            if ((Lines $g "^tick") -eq $n) { Wrong "$($g.Name) does not listen to the keyboard"; return }
        }
    }
    function Open($name) { Start-Beside $name $exe @("-window", "-width", "320", "-height", "200", "+name", $name) }
    # Until it shows a picture at its place beside the other window. It gets there as soon as the program listens to Windows.
    function Show($g, [int]$x) {
        $null = Await $g "Using protocol" 90
        for ($i = 0; $i -lt 100 -and $g.P.MainWindowHandle -eq [IntPtr]::Zero -and !$g.P.HasExited; $i++) { Start-Sleep -Milliseconds 100; $g.P.Refresh() }
        $null = [Win]::MoveWindow($g.P.MainWindowHandle, $x, 0, 336, 239, $true); Drawn $g.P 120
    }
    # A program is in the game, and it is ULTRAQOOKED for it: only then it says the name of a song.
    function In-Game($g) { if (!(Await $g "Using protocol 999" 60) -or !(Await $g "^ULTRAQOOKED" 60)) { Stuck $g } }
    # Online, Join, "Search for local games...". Enter joins the first game of the list, and does nothing as long as there is none.
    function Search-And-Join($g, $picture) {
        $n = Lines $g "Using protocol 999"
        Keys $g $ESC, $FIRST, $DOWN, $ENTER, $FIRST, $ENTER, $FIRST, $DOWN, $ENTER
        Start-Sleep 3; Desktop $picture
        for ($i = 0; $i -lt 30 -and (Lines $g "Using protocol 999") -eq $n; $i++) { Keys $g $ENTER; Start-Sleep 1 }
        In-Game $g
    }
    # Where a program sees player number $n.
    function Place($g, $n) {
        Keys $g $F2; $m = Select-String "^ *${n}:progs/player.mdl: *\d+ +\((.*?)\)" $g.Log | Select-Object -Last 1
        if ($m) { $m.Matches[0].Groups[1].Value } else { Wrong "$($g.Name) does not see player $n"; "0,0,0" }
    }
    # Player number $n steps aside, and another program has to see it, after a moment on a slow computer. A wall or somebody may be in his
    # way, so he tries it to and fro.
    function Runs($g, $n, $other) {
        foreach ($key in $ASIDE, $BACK, $ASIDE) {
            $a = Place $other $n; if (Front $g.P) { Key $key 600 }; Start-Sleep 1; $b = Place $other $n
            $x, $y = 0, 1 | ForEach-Object { [double]($b -split ",")[$_] - [double]($a -split ",")[$_] }; $far = [int][Math]::Sqrt($x * $x + $y * $y)
            Write-Host "$($other.Name) sees $($g.Name) come $far units far, from ($a) to ($b)"
            if ($far -gt 100) { return }
        }
        Wrong "$($g.Name) does not run"
    }

    if ($Part -eq "net") {
        # Both at the same time, for the first picture takes long without a graphics card.
        $h = Open "Host"; $c = Open "Guest"; Show $h 0; Show $c 340
        # Online, New Game: the mode, and from the first group of maps one back to the last, those for playing against each other.
        Keys $h $ESC, $FIRST, $DOWN, $ENTER, $FIRST, $DOWN, $ENTER, $FIRST, $DOWN, $RIGHT, $UP, $UP, $UP, $LEFT; Desktop "net-1-new-game"
        Keys $h $FIRST, $ENTER; In-Game $h; Answers "lqdm1 1/8" 30
        # The other one finds it also while its window is minimized.
        $null = [Win]::ShowWindow($h.P.MainWindowHandle, 6)
        Search-And-Join $c "net-2-list"; $null = Await $h "^Guest joined the server" 30; Answers "lqdm1 2/8" 10
        $null = [Win]::ShowWindow($h.P.MainWindowHandle, 9)
        # To a map where all begin in the same hall and look to its middle, so that they see each other.
        Keys $h $F4; In-Game $h; In-Game $c; Answers "start 2/8" 10
        Runs $c 2 $h; Desktop "net-3-next-map"; Runs $h 1 $c
        Keys $c $F6; $null = Await $h "^Guest left the server" 30; Answers "start 1/8" 10
        Keys $c $F7; In-Game $c; $null = Await $h "^Guest joined the server" 30; Answers "start 2/8" 10
        $null = $h.P.CloseMainWindow(); Ends $h.P 60 0 "Host"; $null = Await $c "^Server disconnected" 30; Keys $c $F8; Desktop "net-4-host-is-gone"
    } else {
        # A server, where a player without a window is already.
        $c = Open "Guest"; Show $c 340; $s = Start-Server; $o = Start-Player "Other"; Answers "lqdm1 1/8" 10
        Search-And-Join $c "join-1-server"; Answers "lqdm1 2/8" 10
        Enter-Line $s "changelevel start"; In-Game $c; $null = Await $o "Using protocol 999" 30; Answers "start 2/8" 10
        Runs $c 2 $c; Desktop "join-2-on-a-server"
        $a = Place $c 1; for ($i = 0; $i -lt 3 -and ($b = Place $c 1) -eq $a; $i++) { }; if ($b -eq $a) { Wrong "Guest does not see Other run" }
        Enter-Line $s "quit"; Ends $s.P 30 0 "the server"; Ends $o.P 30 0 "Other"; $null = Await $o "^Server disconnected" 5; Sees $o 2; $null = Await $c "^Server disconnected" 30
        # Whoever has lost his game finds the next one.
        $s = Start-Server; Search-And-Join $c "join-3-next-server"; Answers "lqdm1 1/8" 10
        Enter-Line $s "quit"; Ends $s.P 30 0 "the next server"; $null = Await $c "^Server disconnected" 30
        # Now he lets others join. When Windows holds a program back whose window is minimized, there are only 10 messages in a second, and
        # everybody else in the game stutters. It has to go on at its pace.
        Keys $c $F9; In-Game $c; $null = [Win]::ShowWindow($c.P.MainWindowHandle, 6)
        $m = Start-Player "Counts" -seconds 12; Ends $m.P 60 0 "Counts"; $gaps = @(Gaps $m | Sort-Object); $half = $gaps[[int]($gaps.Count / 2)]
        $text = "a game with its window minimized sends every {0:f0} ms ({1} messages)" -f $half, $gaps.Count
        if ($half -and $half -lt 50) { "ok  $text" } else { Wrong $text }
        $null = [Win]::ShowWindow($c.P.MainWindowHandle, 9)
        # Somebody signs out of Windows while another one plays in his game, and that one hears of it.
        $o = Start-Player "Last"; $null = Await $c "^Last joined the server" 30; Desktop "join-4-signs-out"
        [Win]::SignOut($c.P.Id); Ends $c.P 60 0 "Guest, signed out"; Ends $o.P 10 0 "Last"; $null = Await $o "^Server disconnected" 5
        Copy-Item "$home_\server.log" $Out
    }
    if (Get-ChildItem $home_ -Recurse -Filter *.new) { Wrong "${Part}: a file could not be replaced" }
    Copy-Item "$home_\id1\config.cfg" $Out
}
if ($Part -eq "server") {
    # What stands in the window of a server. Only a program that belongs to a console can read it, so this is done by another one.
    $read = {
        param($id)
        Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public static class Con {
    [StructLayout(LayoutKind.Sequential)] struct Spot { public short X, Y; }
    [StructLayout(LayoutKind.Sequential)] struct Info { public Spot Size, Cursor; public short Colour, Left, Top, Right, Bottom; public Spot Most; }
    [DllImport("kernel32.dll")] static extern bool FreeConsole();
    [DllImport("kernel32.dll")] static extern bool AttachConsole(uint process);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr CreateFileW(string name, uint access, uint share, IntPtr safe, uint how, uint flags, IntPtr like);
    [DllImport("kernel32.dll")] static extern bool GetConsoleScreenBufferInfo(IntPtr console, out Info info);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool ReadConsoleOutputCharacterW(IntPtr console, [Out] char[] text, uint n, Spot from, out uint got);
    public static string Text(uint process) {
        FreeConsole(); if (!AttachConsole(process)) return "there is no console";
        IntPtr console = CreateFileW("CONOUT$", 0xC0000000, 3, IntPtr.Zero, 3, 0, IntPtr.Zero);
        Info info; uint got; var all = new StringBuilder(); GetConsoleScreenBufferInfo(console, out info);
        var line = new char[info.Size.X];
        for (short y = 0; y <= info.Cursor.Y; y++) { ReadConsoleOutputCharacterW(console, line, (uint)line.Length, new Spot { Y = y }, out got); all.AppendLine(new string(line).TrimEnd()); }
        return all.ToString();
    }
}
"@
        [Con]::Text($id)
    }
    function Shown($g) { Start-Job $read -ArgumentList $g.P.Id | Receive-Job -Wait -AutoRemoveJob }

    # The search asks the neighbours in the network, too, not only this computer. So for a moment the computer is a neighbour of itself, with
    # two more addresses. They belong to no card, for a card would lose the address that the network has given it.
    $near = 1, 251 | ForEach-Object { "192.168.213.$_" }
    foreach ($n in $near) { $null = New-NetIPAddress -InterfaceAlias "Loopback Pseudo-Interface 1" -IPAddress $n -PrefixLength 24 -PolicyStore ActiveStore }
    for ($i = 0; $i -lt 100 -and @((Get-NetIPAddress -IPAddress $near).AddressState -ne "Preferred").Count; $i++) { Start-Sleep -Milliseconds 200 }
    $u = New-Object System.Net.Sockets.UdpClient (New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Parse($near[1])), 26000); $u.Client.ReceiveTimeout = 20000
    Set-Content "$work\asks.txt" "0 slist"; $a = Start-Beside "Asks" $mp @("-basedir", "`"$game`"", "-script", "`"$work\asks.txt`"", "-time", "30")
    $from = New-Object System.Net.IPEndPoint ([System.Net.IPAddress]::Any), 0
    try { $null = $u.Receive([ref]$from); "ok  the search asks $($near[1])" } catch { Wrong "the search does not ask $($near[1])" }
    $u.Close(); $a.P.Kill(); Remove-NetIPAddress -IPAddress $near -Confirm:$false

    # The line that README-WINDOWS.txt gives for a file server.bat.
    $s = Start-Bat (Select-String "^ *(start qooked\.exe -dedicated.*)" "$game\README-WINDOWS.txt").Matches[0].Groups[1].Value; Answers "lqdm1 0/8" 60
    Enter-Line $s "status"; $null = Await $s "^players: 0 active \(8 max\)" 10; Desktop "server-1-status"
    $text = Shown $s; $text
    foreach ($t in "The server runs: 8 places, map lqdm1, UDP port 26000", "Others in your network can join at ([0-9.]+)", "Type commands here", "players: 0 active \(8 max\)") {
        if ($text -match $t) { "ok  its window shows: $($Matches[0])"; if ($Matches[1]) { $address = $Matches[1] } } else { Wrong "the window of the server does not show: $t" }
    }
    $s.P.Refresh(); $ms = $s.P.TotalProcessorTime.TotalMilliseconds; Start-Sleep 5; $s.P.Refresh(); $ms = $s.P.TotalProcessorTime.TotalMilliseconds - $ms
    if ($ms -lt 1000) { "ok  without players it needs $ms ms of a processor in 5 s" } else { Wrong "without players it needs $ms ms of a processor in 5 s" }
    if (Front $s.P) { Key 0x11, 0x03 }; Ends $s.P 30 0 "Ctrl+Break"

    # Two players come, one of them to the address that the window gives to others. They go along to a map where all begin in the same hall, so
    # that they see each other. One is killed: his place is free after a time, which is made short here, and the other goes on.
    # The server goes before all other programs meanwhile, so that only its own pace counts, and not what else this computer has to do.
    $s = Start-Server; $s.P.PriorityClass = "High"; $a = Start-Player "Stays"; $b = Start-Player "Killed" $address; Answers "lqdm1 2/8" 10
    Enter-Line $s "changelevel start"; $null = Await $a "Using protocol 999" 30; $null = Await $b "Using protocol 999" 30
    Enter-Line $s "net_messagetimeout 5"; Start-Sleep 3; $b.P.Kill(); Answers "start 1/8" 60
    if (Front $s.P) { Key 0x11, 0x43 }; Ends $s.P 30 0 "Ctrl+C"; Ends $a.P 30 0 "Stays"; $null = Await $a "^Server disconnected" 5; Sees $a 2
    # By its own clock it has 20 turns in a second and sends as many messages, so each comes 50 ms after the one before. If it waits as Windows
    # likes to, in steps of 15.6 ms, nearly none does.
    $gaps = @(Gaps $a); $good = @($gaps | Where-Object { [Math]::Abs($_ - 50) -lt 1 }).Count; $text = "$good of $($gaps.Count) messages came 50 ms after the one before"
    if ($gaps.Count -gt 100 -and $good * 2 -gt $gaps.Count) { "ok  $text" } else { Wrong "the pace of the server: $text" }

    # A slip in the name of the map: the server says so and takes the map `start`. Commands come from a file, and after that from the window.
    Set-Content "$game\commands.txt" "echo This was in the file"; $s = Start-Bat "qooked.exe -dedicated 8 +map nowhere < commands.txt"
    $null = Await $s "^Couldn't spawn server maps/nowhere.bsp" 30; $null = Await $s "^This was in the file" 10; Answers "start 0/8" 10; Enter-Line $s "map lqdm1"; Answers "lqdm1 0/8" 10
    # When somebody marks the text in the window, whoever writes into it has to wait. The server goes on, and lets a player in.
    if (Front $s.P) { Key 0x11, 0x41 }; for ($i = 0; $i -lt 50 -and $s.P.MainWindowTitle -notmatch "^Select "; $i++) { Start-Sleep -Milliseconds 100; $s.P.Refresh() }
    if ($s.P.MainWindowTitle -notmatch "^Select ") { Wrong "the text in its window cannot be marked" }
    $a = Start-Player "Hears"; Answers "lqdm1 1/8" 30; $null = Await $s "^Hears entered the game" 30; Desktop "server-2-marked"
    # Another server for the same port says so, in a log of its own, and ends.
    $p = Start-Game -options "-dedicated"
    for ($i = 0; $i -lt 150 -and !$p.HasExited -and $p.MainWindowTitle -ne "Qooked"; $i++) { Start-Sleep -Milliseconds 200; $p.Refresh() }
    if ($p.HasExited -or $p.MainWindowTitle -ne "Qooked") { Wrong "port in use: there is no message" }
    Desktop "server-3-port-in-use"; $null = $p.CloseMainWindow(); Ends $p 15 1 "port in use"
    if (!(Select-String -Quiet "port 26000 is in use" "$home_\server-2.log")) { Wrong "port in use: server-2.log does not say so" }
    # When somebody else reads its text, there is no message, or it would not end by itself. The same with a slip in its options.
    $p = Start-Process $exe -WorkingDirectory $game -ArgumentList "-dedicated" -PassThru -RedirectStandardOutput "$Out\led.txt"; $null = $p.Handle
    Ends $p 15 1 "port in use, text in a file"; if (!(Select-String -Quiet "port 26000 is in use" "$Out\led.txt")) { Wrong "port in use: the file does not say so" }
    $p = Start-Process $exe -WorkingDirectory $game -ArgumentList "-dedicated", "-nosuch" -PassThru -RedirectStandardOutput "$Out\led-2.txt" -RedirectStandardError "$Out\led-2-errors.txt"; $null = $p.Handle
    Ends $p 15 2 "a wrong option, text in files"; if (!(Select-String -Quiet 'unknown option "-nosuch"' "$Out\led-2-errors.txt")) { Wrong "a wrong option: the file does not say so" }
    # The first one goes on all the while, and writes on into its own log. The X of its window ends it, still with marked text.
    Answers "lqdm1 1/8" 10; $s.P.Refresh(); $null = $s.P.CloseMainWindow(); Ends $s.P 30 0 "the X of the window"; Ends $a.P 30 0 "Hears"; $null = Await $a "^Server disconnected" 5; $null = Await $s "^The server ends" 5

    # With its text in a file it has its window all the same. Somebody signs out of Windows: the server has to say goodbye before it answers.
    $s = Start-Bat "qooked.exe -dedicated 8 +map lqdm1 > `"$Out\led-3.txt`""; Answers "lqdm1 0/8" 60; $a = Start-Player "Remains"; $null = Await $s "^Remains entered the game" 30
    Enter-Line $s "status"; $null = Await $s "^players: 1 active" 10
    [Win]::SignOut($s.P.Id); if (!(Select-String -Quiet "^The server ends" "$home_\server.log")) { Wrong "signing out: the server answers before it ends" }
    Ends $s.P 10 0 "signing out"; Ends $a.P 10 0 "Remains"; $null = Await $a "^Server disconnected" 5
    foreach ($t in "The server runs", "players: 1 active", "The server ends") { if (Select-String -Quiet $t "$Out\led-3.txt") { "ok  the file says: $t" } else { Wrong "the file with its text does not say: $t" } }

    # Started by another program that reads its text and writes commands into a pipe that stays open. The server does not wait for them, and
    # needs no window: `taskkill` ends it as well.
    $i = New-Object System.Diagnostics.ProcessStartInfo $exe, "-dedicated 8 +map lqdm1"
    $i.WorkingDirectory = $game; $i.UseShellExecute = $false; $i.RedirectStandardInput = $true; $i.RedirectStandardOutput = $true
    $p = [System.Diagnostics.Process]::Start($i); $s = Running "the server" $p "$home_\server.log"; Answers "lqdm1 0/8" 60
    $p.Refresh(); if ($p.MainWindowHandle -ne [IntPtr]::Zero) { Wrong "pipes: there is a window '$($p.MainWindowTitle)'" }
    $p.StandardInput.WriteLine("status"); $null = Await $s "^players: 0 active" 10; taskkill /PID $p.Id; Ends $p 30 0 "taskkill"
    $text = $p.StandardOutput.ReadToEnd(); $text; foreach ($t in "players: 0 active", "The server ends") { if ($text -notmatch $t) { Wrong "pipes: the text does not say: $t" } }
    Get-ChildItem $home_ -Filter *.log | Copy-Item -Destination $Out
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
    # The first picture of a map takes up to 50 seconds without a graphics card, and meanwhile the game hears nothing. Before that it shows
    # that it loads, and may answer once. So ask until it has answered three times, for 90 seconds at most.
    $n = $times = 0
    for ($i = 0; $i -lt 90 -and $times -lt 3 -and !$p.HasExited; $i++) { Key 0x71; Start-Sleep 1; if ((Said).Count -gt $n) { $n = (Said).Count; $times++ } }
    "the game has answered $times times after $i seconds"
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
    $env:VK_DRIVER_FILES = "C:\nothing.json"
    Message "no-vulkan" 1 @("-window")
}
exit $script:bad
