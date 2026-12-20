<#
Free-AI worker: one function per task, verified by lockstep. See docs/free-ai/PLAN.md.

  powershell -ExecutionPolicy Bypass -File tools\free-ai\run.ps1 -MaxTasks 5
  powershell -ExecutionPolicy Bypass -File tools\free-ai\run.ps1 -MaxTasks 1 -NoModel   # plumbing test, no AI call

The model only edits one function. This script does everything else: picks the task,
checks the diff, builds, runs the lockstep check, commits to `free-ai` or throws the change away.
It never pushes; `-FullGate` runs the full gate and pushes `free-ai` only if it passes.
#>
param(
    [int]$MaxTasks = 5,
    [string]$Wt = 'E:\FreeAI\wt',
    [string]$Elf = 'E:\NSMBWRecomp\rust-work\disasm\main.elf',
    [string]$Game = 'E:\Localsend\mariobroswii',
    [string]$Seed = 'E:\NSMBWRecomp\rust-work\gate-seed',
    [string]$Out = 'E:\FreeAI\runs',
    [string]$Router = 'http://127.0.0.1:3001/v1',
    [string]$Model = 'openai/auto:coding',
    [string]$Aider = 'E:\FreeAI\aider-venv\Scripts\aider.exe',
    [switch]$NoModel,
    [switch]$FullGate
)
$ErrorActionPreference = 'Stop'

# --- CPU cap: children inherit this (cargo, rustc, nsmbw-port, node, aider). Cores 6-11, BelowNormal.
$me = Get-Process -Id $PID
$me.ProcessorAffinity = [IntPtr]0xFC0
$me.PriorityClass = 'BelowNormal'
$env:CARGO_BUILD_JOBS = '6'
$env:RUSTUP_HOME = 'E:\Rust\rustup'
$env:CARGO_HOME = 'E:\Rust\cargo'
$env:PATH = "E:\Rust\cargo\bin;$env:PATH"

Set-Location $Wt
$queue = 'docs\free-ai\queue.tsv'
$results = 'docs\free-ai\results.tsv'
New-Item -ItemType Directory -Force $Out, 'docs\free-ai' | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding($false)
if (-not (Test-Path $results)) { [IO.File]::WriteAllText((Join-Path $Wt $results), "address`tresult`tmodel`tnote`n", $utf8) }

function Write-Result($addr, $result, $model, $note) {
    [IO.File]::AppendAllText((Join-Path $Wt $results), "$addr`t$result`t$model`t$($note -replace '[\t\r\n]+', ' ')`n", $utf8)
    Write-Host "$addr  $result  $note"
}
function Undo-Edit { git checkout -q -- . ; git clean -qfd -- src | Out-Null }
function Invoke-Native([string]$exe, [string[]]$argList, [int]$timeoutSec, [string]$log) {
    $p = Start-Process -FilePath $exe -ArgumentList $argList -NoNewWindow -PassThru `
        -RedirectStandardOutput $log -RedirectStandardError "$log.err"
    if (-not $p.WaitForExit($timeoutSec * 1000)) {
        & taskkill /T /F /PID $p.Id | Out-Null
        return -999
    }
    return $p.ExitCode
}

# --- 1. Sync with the shared branch. Stop on a conflict.
git fetch -q origin
git rebase -q origin/rust-guest-memory
if ($LASTEXITCODE -ne 0) { git rebase --abort; throw 'STOP: rebase conflict on free-ai; a person must fix it.' }

# --- 2. Held folders (backticked src/ paths in CONTEXT.md ## Holding) are never touched.
$ctx = Get-Content CONTEXT.md -Raw -Encoding utf8
$holding = ($ctx -split '## Holding')[1] -split '## Current state' | Select-Object -First 1
# Only the part of each claim line before "not `"/"except `" counts ("..., not `src/player/`" is NOT a claim).
$held = foreach ($line in $holding -split "`n" | Where-Object { $_ -match '^- ' -and $_ -notmatch '^- Free-AI worker' }) {
    $claimed = ($line -split 'not\s+`|except\s+`')[0]
    [regex]::Matches($claimed, '`(src/[^`]+?)`') | ForEach-Object { $_.Groups[1].Value.TrimEnd('/') }
}
function Test-Held($file) { foreach ($h in $held) { if ($file -eq $h -or $file.StartsWith("$h/")) { return $true } }; $false }

# --- 3. Build the queue once (delete docs/free-ai/queue.tsv to rebuild it).
if (-not (Test-Path $queue)) {
    $rows = New-Object System.Collections.Generic.List[string]
    $rows.Add("address`tfile`tfunction`tkind`treason")
    # (a) bodies that run but give the wrong answer
    foreach ($tsv in 'docs\rust-plan\main-bodies-left-out.tsv', 'docs\rust-plan\phase15-left-out.tsv') {
        if (-not (Test-Path $tsv)) { continue }
        $lines = Get-Content $tsv -Encoding utf8
        $hdr = $lines[0] -split "`t"
        foreach ($l in $lines | Select-Object -Skip 1) {
            $c = $l -split "`t"; $r = @{}; for ($i = 0; $i -lt $hdr.Count; $i++) { $r[$hdr[$i]] = $c[$i] }
            # only real listing bugs; excluded-*/registered-*/uncalled-* rows are checker limits, not bugs
            if ($r.reason -notmatch 'mismatch' -or $r.reason -match '^(excluded|registered|uncalled)') { continue }
            if (Test-Held $r.file) { continue }
            $fn = 'fn_' + $r.address.Substring(2).ToLower()
            $rows.Add("$($r.address)`t$($r.file)`t$fn`tfix`t$($r.reason)")
        }
    }
    # (b) untabled src/subsystems bodies: typing pass, behaviour must not change
    if (-not (Test-Held 'src/subsystems')) {
        Get-ChildItem src\subsystems\r*.rs | Sort-Object Name | ForEach-Object {
            $f = "src/subsystems/$($_.Name)"
            Select-String -Path $_.FullName -Pattern '^pub unsafe fn (fn_([0-9a-f]{8}))\(' | ForEach-Object {
                $m = $_.Matches[0]
                $rows.Add("0x$($m.Groups[2].Value.ToUpper())`t$f`t$($m.Groups[1].Value)`ttype`tuntabled body: typing pass")
            }
        }
    }
    [IO.File]::WriteAllLines((Join-Path $Wt $queue), $rows, $utf8)
}
$done = @{}; Get-Content $results -Encoding utf8 | Select-Object -Skip 1 | ForEach-Object { $done[($_ -split "`t")[0]] = 1 }
$todo = Get-Content $queue -Encoding utf8 | Select-Object -Skip 1 | Where-Object { -not $done[($_ -split "`t")[0]] }

# Function starts, to cut each listing at the next function.
$starts = New-Object System.Collections.Generic.SortedSet[uint32]
Get-Content docs\rust-plan\phase1-name-table.tsv -Encoding utf8 | Select-Object -Skip 1 | ForEach-Object {
    $a = ($_ -split "`t")[2]; if ($a -match '^0x[0-9a-fA-F]{8}$') { [void]$starts.Add([Convert]::ToUInt32($a.Substring(2), 16)) }
}
Get-Content $queue -Encoding utf8 | Select-Object -Skip 1 | ForEach-Object {
    [void]$starts.Add([Convert]::ToUInt32((($_ -split "`t")[0]).Substring(2), 16))
}

$fails = 0; $n = 0
foreach ($row in $todo) {
    if ($n -ge $MaxTasks) { break }
    $n++
    $addr, $file, $fn, $kind, $reason = $row -split "`t"
    $a = [Convert]::ToUInt32($addr.Substring(2), 16)
    $next = $starts.GetViewBetween($a + 1, [uint32]::MaxValue).Min
    $work = Join-Path $Out $addr; New-Item -ItemType Directory -Force $work | Out-Null

    # --- listing, cut at the next function start
    $env:LEN = '600'; $env:STOP = '0'
    $raw = node tools\disasm-ppc.js $Elf $addr.Substring(2)
    Remove-Item Env:LEN, Env:STOP
    $listing = $raw | Where-Object { $_ -notmatch '^[0-9a-f]{8}:' -or [Convert]::ToUInt32($_.Substring(0, 8), 16) -lt $next }
    [IO.File]::WriteAllLines("$work\listing.txt", [string[]]$listing, $utf8)

    # --- prompt
    $tmpl = Get-Content "tools\free-ai\prompt-$kind.md" -Raw -Encoding utf8
    [IO.File]::WriteAllText("$work\task.md", $tmpl.Replace('{FUNCTION}', $fn).Replace('{ADDRESS}', $addr).Replace('{FILE}', $file).Replace('{REASON}', $reason), $utf8)

    if ($NoModel) { Write-Host "$addr  (no model) listing $($listing.Count) lines, prompt at $work\task.md"; continue }

    # --- 5. the model edits (10-minute cap)
    $env:OPENAI_API_KEY = $env:FREEAI_KEY
    $env:OPENAI_API_BASE = $Router
    $code = Invoke-Native $Aider @('--model', $Model, '--message-file', "$work\task.md", '--read', "$work\listing.txt",
        $file, '--yes-always', '--no-auto-commits', '--no-stream', '--map-tokens', '0', '--no-gitignore',
        '--no-show-model-warnings', '--no-check-update', '--analytics-disable',
        '--chat-history-file', "$work\chat.md", '--input-history-file', "$work\input.txt") 600 "$work\aider.log"
    $reply = "$(Get-Content "$work\aider.log" -Raw -ErrorAction SilentlyContinue)"
    $changed = @(git diff --name-only)
    if ($code -eq -999) { Undo-Edit; Write-Result $addr 'fail' $Model 'aider timed out'; $fails++ }
    elseif ($reply -match 'RateLimitError|No provider available|ServiceUnavailableError') {
        Undo-Edit; Write-Result $addr 'router-limit' $Model 'router limit'; Write-Host 'STOP: router out of free quota.'; break
    }
    elseif ($changed.Count -eq 0) {
        $why = ([regex]::Matches($reply, 'SKIP:\s*([^\r\n]+)') | Select-Object -Last 1).Groups[1].Value
        Write-Result $addr 'skip' $Model $(if ($why) { $why } else { 'no change' }); $fails = 0; continue
    }
    else {
        # --- 7. only this file, only inside this function
        $ok = ($changed.Count -eq 1 -and $changed[0] -eq $file)
        if ($ok) {
            $src = Get-Content $file -Encoding utf8
            $start = ($src | Select-String -Pattern "^pub unsafe fn $fn\(" | Select-Object -First 1).LineNumber
            $end = $start; while ($end -lt $src.Count -and $src[$end - 1] -ne '}') { $end++ }
            $docStart = $start; while ($docStart -gt 1 -and $src[$docStart - 2] -match '^\s*(///|#\[)') { $docStart-- }
            foreach ($h in (git diff -U0 -- $file | Select-String '^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@')) {
                $s = [int]$h.Matches[0].Groups[1].Value; $c = if ($h.Matches[0].Groups[2].Success) { [int]$h.Matches[0].Groups[2].Value } else { 1 }
                if ($s -lt $docStart -or ($s + [Math]::Max($c, 1) - 1) -gt $end) { $ok = $false }
            }
        }
        if (-not $ok) { Undo-Edit; Write-Result $addr 'fail' $Model "edit outside $fn"; $fails++ }
        else {
            # --- 8. cargo check
            $code = Invoke-Native 'cargo' @('check', '--lib', '-q') 1800 "$work\check.log"
            if ($code -ne 0) { Undo-Edit; Write-Result $addr 'fail' $Model 'cargo check failed'; $fails++ }
            else {
                # --- 9. lockstep with only this body switched in (builds first)
                $runOut = Join-Path $work 'gate'
                $code = Invoke-Native 'powershell' @('-ExecutionPolicy', 'Bypass', '-File', 'scripts\rust-gate.ps1', '-Game', $Game,
                    '-Seed', $Seed, '-Out', $runOut, '-Set', $addr) 3600 "$work\gate.log"
                $run = Get-ChildItem $runOut -Directory -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 1
                $stat = if ($run) { Select-String -Path "$($run.FullName)\run.log" -Pattern ("^native body 0x{0:x8}: validated=(\d+) failed=(\d+)" -f $a) | Select-Object -First 1 }
                $pass = (Select-String -Path "$work\gate.log" -Pattern '^PASS' -Quiet) -and $stat -and
                        [int]$stat.Matches[0].Groups[1].Value -gt 0 -and [int]$stat.Matches[0].Groups[2].Value -eq 0
                if (-not $pass) {
                    $why = if ($stat) { $stat.Line } elseif ($code -eq -999) { 'gate timed out' } else { 'gate failed or body never called' }
                    Undo-Edit; Write-Result $addr 'fail' $Model $why; $fails++
                } else {
                    git add -- $file
                    git -c user.name='Jett Irgens' -c user.email='witherblitzplayz@gmail.com' commit -q -m "free-ai: $kind $fn ($addr)" -m "Model: $Model. Lockstep: $($stat.Line)"
                    Write-Result $addr 'pass' $Model $stat.Line; $fails = 0
                }
            }
        }
    }
    if ($fails -ge 5) { Write-Result 'STOPPED' 'stop' '' '5 fails in a row'; break }
}

# --- results.tsv is committed with the batch so the next run (and other AIs) can see it.
git add -- $results $queue
git -c user.name='Jett Irgens' -c user.email='witherblitzplayz@gmail.com' commit -q -m 'free-ai: results' 2>$null

if ($FullGate) {
    $code = Invoke-Native 'powershell' @('-ExecutionPolicy', 'Bypass', '-File', 'scripts\rust-gate.ps1', '-Game', $Game,
        '-Seed', $Seed, '-Out', "$Out\full") 12600 "$Out\full-gate.log"
    if (Select-String -Path "$Out\full-gate.log" -Pattern '^PASS' -Quiet) {
        git push -q origin free-ai
        Write-Host 'Full gate PASS: pushed free-ai. A person or a stronger AI merges it into rust-guest-memory.'
    } else {
        Write-Host "Full gate FAIL (see $Out\full-gate.log): free-ai not pushed. Revert the newest free-ai commits one at a time and re-run with -FullGate."
    }
}
