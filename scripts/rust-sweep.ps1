# Course sweep for Rust bodies: the lockstep check of scripts/rust-gate.ps1 on other courses than 1-1.
# The original code drives the game and each switched body is run on a shadow machine with the same
# inputs and compared, so no baseline is needed: a body passes when its checks pass. Each course is
# entered through --course from a World 1 map state (made once from the seed save) while holding right
# and hopping, as scripts/courses.ps1 does, for about 15 seconds of game time.
#
#   scripts/rust-sweep.ps1 -Game <extracted SMNE01 rev 1 folder> -Seed <save folder> -Out <folder>
#                          [-Only 01-02,04-02] [-Set 0x...,0x...] [-SetFile <file>] [-Budget 32] [-Exe <port exe>]
#
# -Set/-SetFile limit the run to those bodies (comma-separated hex addresses); without them every
# GATED body runs, which is much slower. Each course's log is <Out>\<course>.log ("native body ..."
# lines per body, "native lockstep mismatch" lines for failures); <Out>\summary.txt has one line per
# course. A course already in the summary is skipped, so a stopped sweep resumes.
# Build first (cargo build --profile quick -p frontend); copy the exe elsewhere and pass -Exe to keep
# building while a sweep runs.
param(
    [Parameter(Mandatory)][string]$Game,
    [Parameter(Mandatory)][string]$Seed,
    [Parameter(Mandatory)][string]$Out,
    [string[]]$Only,
    [string]$Set = '',
    [string]$SetFile = '',
    [int]$Budget = 32,
    [string]$Exe = ''
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
if (-not $Exe) { $Exe = Join-Path $repo 'target\quick\nsmbw-port.exe' }
$press = Join-Path $repo 'scripts\to-map.press'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
function New-Saves($dir) {
    $save = Join-Path $dir 'saves\nand\title\00010000\534d4e45\data'
    New-Item -ItemType Directory -Force $save | Out-Null
    Copy-Item (Join-Path $Seed '*') $save
}
function Start-Port($dir, $argv, $log) {
    $p = Start-Process -FilePath $Exe -ArgumentList $argv -WorkingDirectory $dir -NoNewWindow -PassThru -RedirectStandardOutput $log -RedirectStandardError "$log.err"
    $null = $p.Handle
    try { $p.PriorityClass = 'BelowNormal' } catch {}
    $p.WaitForExit()
}
$state = Join-Path $Out 'map.state'
if (-not (Test-Path $state)) {
    $dir = Join-Path $Out 'state'
    New-Saves $dir
    Remove-Item Env:NSMBW_RUST_BODIES -ErrorAction SilentlyContinue
    Start-Port $dir @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--press-file', $press, '--save-state', "6090:$state", '--frames', '6091') (Join-Path $Out 'state.log')
    if (-not (Test-Path $state)) { throw 'no map state (see state.log)' }
}
if ($SetFile) { $Set = (Get-Content $SetFile -Raw).Trim() }
$env:NSMBW_RUST_MEMCPY = '1'
$env:NSMBW_RUST_BODIES = '1'
$env:NSMBW_RUST_BODIES_VALIDATE = "$Budget"
$env:NSMBW_RUST_BODIES_SET = $Set
$moves = @('6250:down+1:900') + (0..21 | ForEach-Object { "$(6260 + 40 * $_):2:20" })
$courses = Get-ChildItem (Join-Path $Game 'files\Stage') -Filter '??-??.arc' | ForEach-Object { $_.BaseName }
if ($Only) { $Only = $Only -split ','; $courses = $courses | Where-Object { $Only -contains $_ } }
$summary = Join-Path $Out 'summary.txt'
foreach ($c in $courses) {
    if ((Test-Path $summary) -and (Select-String -Path $summary -Pattern "^$c`: " -Quiet)) { continue }
    $log = Join-Path $Out "$c.log"
    $dir = Join-Path $Out "run-$c"
    if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
    New-Saves $dir
    $a = @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--load-state', $state, '--press-file', $press, '--course', $c, '--watch-player', '--frames', '1110')
    foreach ($m in $moves) { $a += @('--press', $m) }
    Start-Port $dir $a $log
    Get-Content "$log.err" | Add-Content $log
    Remove-Item "$log.err"
    Remove-Item -Recurse -Force $dir
    $tot = (Select-String -Path $log -Pattern '^native bodies:' | Select-Object -Last 1).Line
    "{0}: {1}" -f $c, $tot | Add-Content -Encoding utf8 $summary
    "{0}: {1}" -f $c, $tot
}
