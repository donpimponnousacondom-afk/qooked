# Starts the unpacked Qooked on a Windows computer without a graphics card, as a player does, and keeps what is to be seen.
#
#   tools/release/windows/try.ps1 -Part play|title|errors|measure -Zip FILE -Out FOLDER
#
#   play     loads a map, takes a picture, saves, ends by itself; then a second start that has to keep the settings
#   title    a double click without any options, closed with the X of the window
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
    Invoke-WebRequest $url -OutFile $to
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
    foreach ($f in "config.cfg", "try.sav", "qooked0000.png", "qooked0001.png", "..\history.txt") { if (!(Test-Path "$home_\id1\$f")) { Wrong "play: there is no $f" } }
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
