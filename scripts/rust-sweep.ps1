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
#
# -Scenes <file> runs a scene list instead of the courses: one run a line, `<name> <boot|fresh|map> [args]`
# (# comments). `boot` starts the game fresh from the seed save and plays scripts/to-map.press (boot,
# title, file select, players, the World 1 map) with the bodies on; its args must give --frames.
# `fresh` is the same without to-map.press: its args give their own --press-file (an absolute path).
# `map` starts from the World 1 map state like a course and enters the course under the cursor
# (pass --course <w>-<l>[:<area>[:<entrance>]], other --press lines, ...), holding right and hopping
# as above for -Frames fields (a --frames among the args wins). `env:NAME=VALUE` among the args sets an environment variable for that
# run only (e.g. env:NSMBW_POWER_UP=4). Logs are <Out>\<name>.log; summary.txt as for courses.
param(
    [Parameter(Mandatory)][string]$Game,
    [Parameter(Mandatory)][string]$Seed,
    [Parameter(Mandatory)][string]$Out,
    [string[]]$Only,
    [string]$Set = '',
    [string]$SetFile = '',
    [int]$Budget = 32,
    [string]$Exe = '',
    [string]$Scenes = '',
    [int]$Frames = 1110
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
$summary = Join-Path $Out 'summary.txt'
function Close-Run($name, $log) {
    Get-Content "$log.err" | Add-Content $log
    Remove-Item "$log.err"
    $tot = (Select-String -Path $log -Pattern '^native bodies:' | Select-Object -Last 1).Line
    "{0}: {1}" -f $name, $tot | Add-Content -Encoding utf8 $summary
    "{0}: {1}" -f $name, $tot
}
if ($Scenes) {
    foreach ($line in Get-Content $Scenes) {
        $line = ($line -split '#')[0].Trim()
        if (-not $line) { continue }
        $words = $line -split '\s+'
        $name, $kind, $rest = $words[0], $words[1], @($words | Select-Object -Skip 2)
        if ((Test-Path $summary) -and (Select-String -Path $summary -Pattern "^$([regex]::Escape($name)): " -Quiet)) { continue }
        $envs = @($rest | Where-Object { $_ -like 'env:*' })
        $args2 = @($rest | Where-Object { $_ -notlike 'env:*' })
        $log = Join-Path $Out "$name.log"
        $dir = Join-Path $Out "run-$name"
        if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
        New-Saves $dir
        $a = @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--watch-player')
        if ($kind -ne 'fresh') { $a += @('--press-file', $press) }
        if ($kind -eq 'map') {
            $a += @('--load-state', $state, '--frames', "$Frames")
            foreach ($m in $moves) { $a += @('--press', $m) }
        } elseif ($kind -notin @('boot', 'fresh')) { throw "scene ${name}: kind is boot, fresh or map, not $kind" }
        $a += $args2
        foreach ($e in $envs) { $k, $v = $e.Substring(4) -split '=', 2; Set-Item "Env:$k" $v }
        try { Start-Port $dir $a $log } finally { foreach ($e in $envs) { Remove-Item ("Env:" + ($e.Substring(4) -split '=', 2)[0]) -ErrorAction SilentlyContinue } }
        Remove-Item -Recurse -Force $dir
        Close-Run $name $log
    }
    return
}
$courses = Get-ChildItem (Join-Path $Game 'files\Stage') -Filter '??-??.arc' | ForEach-Object { $_.BaseName }
if ($Only) { $Only = $Only -split ','; $courses = $courses | Where-Object { $Only -contains $_ } }
$summary = Join-Path $Out 'summary.txt'
foreach ($c in $courses) {
    if ((Test-Path $summary) -and (Select-String -Path $summary -Pattern "^$c`: " -Quiet)) { continue }
    $log = Join-Path $Out "$c.log"
    $dir = Join-Path $Out "run-$c"
    if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
    New-Saves $dir
    $a = @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--load-state', $state, '--press-file', $press, '--course', $c, '--watch-player', '--frames', "$Frames")
    foreach ($m in $moves) { $a += @('--press', $m) }
    Start-Port $dir $a $log
    Get-Content "$log.err" | Add-Content $log
    Remove-Item "$log.err"
    Remove-Item -Recurse -Force $dir
    $tot = (Select-String -Path $log -Pattern '^native bodies:' | Select-Object -Last 1).Line
    "{0}: {1}" -f $c, $tot | Add-Content -Encoding utf8 $summary
    "{0}: {1}" -f $c, $tot
}
