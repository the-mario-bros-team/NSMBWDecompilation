# The Rust-body gate (docs/RUST_PLAN.md): the seeded 1-1 replay, interpreted and headless (9700 fields), with
# the switched Rust bodies running in lockstep, compared hash by hash with scripts/rust-gate-baseline.txt.
#
# The baseline is the interpreter-only replay (no bodies switched in) of the same seed and press file:
# `NSMBW_RUST_BODIES_SET=0xdeadbeef` with 9700 frames. It was regenerated on 2026-12-08 because the
# 2026-11-27 file was recorded before the Phase 3 HLE work changed how many instructions the game executes
# (13,194,609,027 then, 13,216,297,630 now). A body run that matches it proves the Rust bodies change no
# guest-visible state over the whole replay.
#
#   scripts/rust-gate.ps1 -Game <extracted SMNE01 rev 1 folder> -Seed <save folder> [-Set 0x800643F0,...]
#                         [-Mode 1|accounted] [-Budget 256] [-Out <runs folder>] [-NoBuild] [-Instructions <n>]
#                         [-GxBaseline <reference log with GX hashes>] [-AudioBaseline <reference WAV>] [-SdkHooks <file>]
#   scripts/rust-gate.ps1 -BaselineLog <reference log> -CandidateLog <candidate log> [-CompareGx] [-CompareEfb] [-CompareXfb]
#                         [-BaselineWav <reference WAV> -CandidateWav <candidate WAV>] [-RequirePcmReceipt]
#
# -Seed is a folder holding wiimj2d.sav and banner.bin. Make it once: run the replay below with no seed
# and no NSMBW_RUST_* variables, then copy saves\nand\title\00010000\534d4e45\data from its folder. The
# save comes from your own game, so it never goes in the repo.
# Passing means: all 98 hashes equal, the unswitched run's instruction count (it depends on the seed save:
# 13,216,297,630 with the owner's, the default; pass yours with -Instructions), and no failed body. Each body's own
# counts are printed: a body with validated=0 was never called, so the run proves nothing about it.
# A run that ends "still waiting on <addr>" fails: the checker checks one call at a time, and a body whose
# call never returns (a thread's main loop) stops every later check.
[CmdletBinding(DefaultParameterSetName = 'Replay')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Replay')][string]$Game,
    [Parameter(Mandatory, ParameterSetName = 'Replay')][string]$Seed,
    [Parameter(ParameterSetName = 'Replay')][string]$Set = '',
    [Parameter(ParameterSetName = 'Replay')][string]$Mode = '1',
    [Parameter(ParameterSetName = 'Replay')][int]$Budget = 256,
    [Parameter(ParameterSetName = 'Replay')][string]$Out = (Join-Path ([IO.Path]::GetTempPath()) 'nsmbw-rust-gate'),
    [Parameter(ParameterSetName = 'Replay')][switch]$NoBuild,
    [Parameter(ParameterSetName = 'Replay')][string]$Instructions = '13216297630',
    [Parameter(ParameterSetName = 'Replay')][string]$GxBaseline,
    [Parameter(ParameterSetName = 'Replay')][string]$AudioBaseline,
    [Parameter(ParameterSetName = 'Replay')][string]$SdkHooks,
    [Parameter(Mandatory, ParameterSetName = 'Logs')][string]$BaselineLog,
    [Parameter(Mandatory, ParameterSetName = 'Logs')][string]$CandidateLog,
    [Parameter(ParameterSetName = 'Logs')][switch]$CompareGx,
    [Parameter(ParameterSetName = 'Logs')][switch]$CompareEfb,
    [Parameter(ParameterSetName = 'Logs')][switch]$CompareXfb,
    [Parameter(ParameterSetName = 'Logs')][string]$BaselineWav,
    [Parameter(ParameterSetName = 'Logs')][string]$CandidateWav,
    [Parameter(ParameterSetName = 'Logs')][switch]$RequirePcmReceipt
)
$ErrorActionPreference = 'Continue'
. (Join-Path $PSScriptRoot 'replay-parity.ps1')

function Compare-ReplayHashes($Expected, $Actual, $Stream) {
    $same = 0
    $firstDifference = $null
    foreach ($field in ((@($Expected.Keys) + @($Actual.Keys)) | Sort-Object -Unique)) {
        if ($Expected.ContainsKey($field) -and $Actual.ContainsKey($field) -and $Expected[$field] -eq $Actual[$field]) {
            $same++
        } elseif ($null -eq $firstDifference) {
            $firstDifference = if (-not $Actual.ContainsKey($field)) {
                "field $field is missing"
            } elseif (-not $Expected.ContainsKey($field)) {
                "field $field is unexpected"
            } else {
                "field $field expected $($Expected[$field]), got $($Actual[$field])"
            }
        }
    }
    $summary = "$Stream hashes $same/$($Expected.Count)"
    if ($null -ne $firstDifference) { $summary += " (first difference at $firstDifference)" }
    return @{ Passed = ($null -eq $firstDifference); Summary = $summary }
}

function Compare-ReplayPcm($Expected, $Actual) {
    if ($Expected.Digest -ne $Actual.Digest -or $Expected.Frames -ne $Actual.Frames) {
        throw "PCM mismatch: expected $($Expected.Frames) stereo frames ($($Expected.Digest)), got $($Actual.Frames) ($($Actual.Digest))."
    }
    "PASS: PCM $($Actual.Frames) stereo frames, SHA-256 $($Actual.Digest)"
}

if ($PSCmdlet.ParameterSetName -eq 'Logs') {
    try {
        if (([bool]$BaselineWav -ne [bool]$CandidateWav) -or ($RequirePcmReceipt -and -not $BaselineWav)) {
            throw 'Specify both -BaselineWav and -CandidateWav.'
        }
        $referenceRam = Read-ReplayHashes $BaselineLog 'RAM'
        $candidateRam = Read-ReplayHashes $CandidateLog 'RAM'
        $ram = Compare-ReplayHashes $referenceRam $candidateRam 'RAM'
        if (-not $ram.Passed) { "FAIL: $($ram.Summary)"; exit 1 }
        "PASS: $($ram.Summary)"
        $graphics = @(
            if ($CompareGx) { 'GX' }
            if ($CompareEfb) { 'EFB' }
            if ($CompareXfb) { 'XFB' }
        )
        if ($CompareEfb -or $CompareXfb) {
            $expectedRenderer = Read-ReplayRenderer $BaselineLog
            $actualRenderer = Read-ReplayRenderer $CandidateLog
            if ($expectedRenderer -cne $actualRenderer) {
                throw "EFB renderer mismatch. Expected '$expectedRenderer', got '$actualRenderer'."
            }
        }
        foreach ($stream in $graphics) {
            $referenceHashes = Read-ReplayHashes $BaselineLog $stream $referenceRam
            $candidateHashes = Read-ReplayHashes $CandidateLog $stream $candidateRam
            $result = Compare-ReplayHashes $referenceHashes $candidateHashes $stream
            if (-not $result.Passed) { "FAIL: $($result.Summary)"; exit 1 }
            "PASS: $($result.Summary)"
        }
        if ($BaselineWav) {
            $referencePcm = Read-ReplayPcm $BaselineWav
            $candidatePcm = Read-ReplayPcm $CandidateWav
            Assert-ReplayPcmReceipt $BaselineLog $referencePcm $RequirePcmReceipt.IsPresent
            Assert-ReplayPcmReceipt $CandidateLog $candidatePcm $RequirePcmReceipt.IsPresent
            Compare-ReplayPcm $referencePcm $candidatePcm
        }
    } catch {
        "FAIL: $_"
        exit 1
    }
    exit 0
}

$repo = Split-Path $PSScriptRoot -Parent
try {
    $referenceRam = Read-ReplayHashes (Join-Path $PSScriptRoot 'rust-gate-baseline.txt') 'RAM'
    if ($GxBaseline) { $referenceGx = Read-ReplayHashes $GxBaseline 'GX' $referenceRam }
    if ($AudioBaseline) { $referencePcm = Read-ReplayPcm $AudioBaseline }
    if ($SdkHooks) { $SdkHooks = (Resolve-Path -LiteralPath $SdkHooks -ErrorAction Stop).ProviderPath }
} catch {
    "FAIL: $_"
    exit 1
}
if (-not $NoBuild) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { 'cargo is not on PATH (set RUSTUP_HOME, CARGO_HOME and PATH for your Rust install first)'; exit 1 }
    # 4 jobs at below-normal priority: the PC may be in use.
    $p = Start-Process cargo -ArgumentList 'build', '--profile', 'quick', '-p', 'frontend', '-j', '4' -WorkingDirectory $repo -NoNewWindow -PassThru -RedirectStandardError "$Out-build.err" -RedirectStandardOutput "$Out-build.out"
    $null = $p.Handle  # without this, ExitCode reads empty after WaitForExit
    try { $p.PriorityClass = 'BelowNormal' } catch {}
    $p.WaitForExit()
    if ($p.ExitCode -ne 0) { 'BUILD FAILED'; Select-String -Path "$Out-build.err" -Pattern '^error' -Context 0, 8 | Select-Object -First 6 | ForEach-Object { "$_" }; exit 1 }
}
$run = Join-Path $Out (Get-Date -Format 'MMdd-HHmmss')
$save = Join-Path $run 'saves\nand\title\00010000\534d4e45\data'
New-Item -ItemType Directory -Force $save | Out-Null
Copy-Item (Join-Path $Seed '*') $save
$env:NSMBW_RUST_MEMCPY = '1'
$env:NSMBW_RUST_BODIES = $Mode
$env:NSMBW_RUST_BODIES_VALIDATE = "$Budget"
$env:NSMBW_RUST_BODIES_SET = $Set
$gameArg = '"{0}"' -f ($Game -replace '(\\+)$', '$1$1')
$pressFileArg = '"{0}"' -f (Join-Path $repo 'scripts\1-1.press')
$replayArgs = @('--game', $gameArg, '--interpreter', '--headless', '--unpaced', '--no-audio', '--press-file', $pressFileArg, '--frames', '9700', '--hash-every', '100')
if ($GxBaseline) { $replayArgs += '--hash-gx' }
if ($AudioBaseline) { $replayArgs += @('--wav', 'replay.wav') }
if ($SdkHooks) { $replayArgs += @('--sdk-hooks', ('"{0}"' -f $SdkHooks)) }
$p = Start-Process (Join-Path $repo 'target\quick\nsmbw-port.exe') -ArgumentList $replayArgs -WorkingDirectory $run -NoNewWindow -PassThru -RedirectStandardOutput "$run\run.log" -RedirectStandardError "$run\run.err"
$null = $p.Handle
try { $p.PriorityClass = 'BelowNormal' } catch {}
$p.WaitForExit()
try {
    $candidateRam = Read-ReplayHashes "$run\run.log" 'RAM'
    $ram = Compare-ReplayHashes $referenceRam $candidateRam 'RAM'
    $gx = $null
    if ($GxBaseline) {
        $candidateGx = Read-ReplayHashes "$run\run.log" 'GX' $candidateRam
        $gx = Compare-ReplayHashes $referenceGx $candidateGx 'GX'
    }
    if ($AudioBaseline) { Compare-ReplayPcm $referencePcm (Read-ReplayPcm (Join-Path $run 'replay.wav')) }
} catch {
    "FAIL: $_"
    "run: $run"
    exit 1
}
$ins = Select-String -Path "$run\run.log" -Pattern 'guest: (\d+) instructions' | ForEach-Object { $_.Matches[0].Groups[1].Value }
$bodies = (Select-String -Path "$run\run.log" -Pattern '^native bodies:' | Select-Object -Last 1).Line
$pass = ($p.ExitCode -eq 0 -and $ram.Passed -and ($null -eq $gx -or $gx.Passed) -and $ins -eq $Instructions -and $bodies -match '\bfailed=0\b' -and $bodies -notmatch 'still waiting')
'{0}: {1}, instructions {2}, {3}' -f $(if ($pass) { 'PASS' } else { 'FAIL' }), $ram.Summary, $ins, $bodies
if ($null -ne $gx) { $gx.Summary }
if ($p.ExitCode -ne 0) { "replay process exited with code $($p.ExitCode)" }
Select-String -Path "$run\run.log" -Pattern '^native body ' | ForEach-Object { "  $($_.Line)" }
Select-String -Path "$run\run.err" -Pattern 'mismatch' | Select-Object -First 3 | ForEach-Object { "  $($_.Line)" }
"run: $run"
if (-not $pass) { exit 1 }
