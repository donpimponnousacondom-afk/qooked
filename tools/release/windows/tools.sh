#!/usr/bin/env bash
# Gets what Qooked is compiled with on a Windows computer of GitHub's, everything at the same time: Blood, SDL3 and the headers of Vulkan.
#
#   tools/release/windows/tools.sh          in Git Bash. Blood is in PATH from the next step of the job on, SDL3.dll in dist/
#   tools/release/windows/tools.sh --data   LibreQuake for the tests as well, and SDL3.dll where they find it
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Git Bash has no unzip. This one knows what is asked of it here and in get-data.sh: unzip -q ZIP NAME... -d FOLDER
mkdir "$work/bin"
cat > "$work/bin/unzip" <<'U'
#!/usr/bin/env bash
exec 7z x -y -bso0 -bsp0 "-o$(cygpath -w "${*: -1}")" "${@:2:$#-3}"
U
chmod +x "$work/bin/unzip"
export PATH="$work/bin:$PATH"

blood() {
  local version
  version=$(sed -nE 's/.*toolchain: *"([0-9.]+)".*/\1/p' workspace.blood)
  curl -fsSL --retry 5 --retry-delay 10 -o "$work/install.ps1" "https://raw.githubusercontent.com/anomalyco/blood/v$version/tools/install/install.ps1"
  cat > "$work/blood.ps1" <<'P'
param([string]$Version)
$ErrorActionPreference = "Stop"
# A server that is too busy for a moment stops nothing, also not in the downloads of install.ps1.
foreach ($web in "Invoke-WebRequest", "Invoke-RestMethod") {
  $PSDefaultParameterValues["${web}:MaximumRetryCount"] = 5
  $PSDefaultParameterValues["${web}:RetryIntervalSec"] = 10
}
# It checks the SHA-256. What it would say about the other tools on this computer the build shows anyway, and the PATH of the account is not
# read again in this job: nine seconds for nothing.
& "$PSScriptRoot\install.ps1" -Version $Version -SkipDoctor -NoPathUpdate
if (!(Test-Path "$env:LOCALAPPDATA\Programs\Blood\bin\blood.exe")) { throw "Blood is not there" }
"$env:LOCALAPPDATA\Programs\Blood\bin" | Out-File $env:GITHUB_PATH -Append
P
  pwsh -NoProfile -File "$(cygpath -w "$work/blood.ps1")" -Version "$version"
}
sdl() {
  local sdl=SDL3-3.4.22 to=pkg/plat/.deps/sdl3
  curl -fsSL --retry 5 --retry-delay 10 -o "$work/sdl.zip" https://github.com/libsdl-org/SDL/releases/download/release-3.4.22/SDL3-devel-3.4.22-VC.zip
  echo "8e2abf2c6a0d91593b1cc9af6da5368f916da7fc8defae1bb1921247ba30954b  $work/sdl.zip" | sha256sum -c --quiet
  unzip -q "$work/sdl.zip" "$sdl/include/*" "$sdl/lib/x64/*" -d "$work"
  mkdir -p $to/windows-x64 dist
  cp -R "$work/$sdl/include" $to/include
  cp "$work/$sdl/lib/x64/SDL3.lib" $to/windows-x64/
  cp "$work/$sdl/lib/x64/SDL3.dll" dist/
  # A test that asks for nothing does not even get PATH. Then Windows looks for a DLL only in the folders of the system.
  if [ -n "$data" ]; then cp dist/SDL3.dll /c/Windows/System32/; fi
}

data=
case ${1:-} in '') ;; --data) data=1 ;; *) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" >&2; exit 64 ;; esac
blood & jobs=$!
sdl & jobs+=" $!"
tools/deps/vulkan.sh headers & jobs+=" $!"
if [ -n "$data" ]; then tools/get-data.sh --dev & jobs+=" $!"; fi
for job in $jobs; do wait "$job"; done
