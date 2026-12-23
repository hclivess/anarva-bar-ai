# Installs Anarva (the Rust core, core-rs) into the BAR data dir: the AI's info and options and its library.
#   tools/install.ps1                 builds nothing; installs core-rs/target/release/SkirmishAI.dll, and only after
#                                     tools/gate.py stamped a pass on this code
#   tools/install.ps1 -Dll <path>     installs another build of the library
#   tools/install.ps1 -Latest         installs the newest code though the gate has not stamped it (owner, 2026-12-23:
#                                     "always install the latest version"). Only the stamp is passed over: the library's
#                                     age and the running game are checked as ever, and no stamp is written
# One install only (owner, 2026-11-26): AI/Skirmish/Anarva/stable.
param(
    [string]$BarData = "C:\Hry\Beyond-All-Reason\data",
    [string]$Dll = "",
    [switch]$Latest
)
$ErrorActionPreference = "Stop"
$root = Join-Path $PSScriptRoot ".."
$src = Join-Path $root "Anarva\stable"
$dst = Join-Path $BarData "AI\Skirmish\Anarva\stable"
if (-not $Dll) { $Dll = Join-Path $root "core-rs\target\release\SkirmishAI.dll" }
if (-not (Test-Path $Dll)) { throw "$Dll not found (cargo build --release in core-rs first)" }
# a DLL older than the code it is built from installs old code: gate04 (2026-12-04) played gate03's build because the
# commit had been built into target/tools3 only. Refused, nothing changed
$newest = Get-ChildItem (Join-Path $root "core-rs\src") -Recurse -Filter *.rs | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ((Get-Item $Dll).LastWriteTime -lt $newest.LastWriteTime) { throw "$Dll is older than $($newest.FullName): build it first (cargo build --release in core-rs); nothing was changed" }
# No install without the gates passed on this code (owner, 2026-12-09: "only retroactive gates" keep the work grounded):
# tools/gate.py plays 30 minutes in memory, runs the decision gate's ratchet and perf_check, and stamps a pass. A source
# file changed after the stamp has not passed them. Refused, nothing changed
$stamp = Join-Path $root "runs\gate_stamp.json"
if ($Latest) { Write-Host "installed on the owner's standing word, not on a gate stamp" }
elseif (-not (Test-Path $stamp)) { throw "no gate stamp ($stamp): run python -I tools/gate.py first; nothing was changed" }
elseif (-not ((Get-Content $stamp -Raw) -match '"pass":\s*true')) { throw "the gate stamp does not say pass: run python -I tools/gate.py; nothing was changed" }
elseif ((Get-Item $stamp).LastWriteTime -lt $newest.LastWriteTime) { throw "$($newest.FullName) changed after the gates passed: run python -I tools/gate.py; nothing was changed" }

# A running game (or the lobby) holds the installed library open: removing the folder then deletes everything except
# the locked DLL and leaves a broken install (2026-11-25). Check the lock first and change nothing if it is held.
$oldDll = Join-Path $dst "SkirmishAI.dll"
if (Test-Path $oldDll) {
    try { $fs = [IO.File]::Open($oldDll, 'Open', 'ReadWrite', 'None'); $fs.Close() }
    catch { throw "$oldDll is in use (close Beyond All Reason, lobby included, and run again): nothing was changed" }
}
if (Test-Path $dst) { Remove-Item -Recurse -Force $dst }
New-Item -ItemType Directory -Force $dst | Out-Null
Copy-Item -Force (Join-Path $src "AIInfo.lua") $dst
Copy-Item -Force (Join-Path $src "AIOptions.lua") $dst
Copy-Item -Force $Dll (Join-Path $dst "SkirmishAI.dll")
Write-Host "installed $Dll -> $dst"
