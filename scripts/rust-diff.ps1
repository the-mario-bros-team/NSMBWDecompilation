<#
.SYNOPSIS
Per-function differential test: every Rust body against the original PowerPC
code from the same seeded states (crates/diff-test). No gameplay needed.

.DESCRIPTION
For each body, both sides start from the same registers and memory. Calls
leaving the function are recorded and given the same scripted result; a callee
is run for real on both sides when the two cannot be compared otherwise (a
direct Rust-to-Rust call, a pointer to a local, an argument it may not read).
Loads, stores, hardware writes, call targets and arguments, and the return
value are compared. The report has one line per body: pass, FAIL (with the
seed), alias (differs only when two pointer arguments are the same object),
suspect (a difference that running the callee could neither confirm nor
clear), untested (with why) or crash, and how many of the original's branch
outcomes the passing states took.

Every other state is steered: a word the original dereferenced or compared
in an earlier state is changed, to get further and to take the other side of
a branch. Game constants are never changed. The search is the same each time,
so -Only <address> -Seed <n> replays state n of a report.

.EXAMPLE
scripts/rust-diff.ps1 -Game C:\NSMBW-rust\game -Rels C:\NSMBW-rust\work\rels\elf

.EXAMPLE
scripts/rust-diff.ps1 -Game C:\game -Rels C:\rels\elf -Only 0x80b1dfe0 -Seed 3
#>
param(
    # Extracted SMNE01 rev 1 folder (sys\main.dol).
    [Parameter(Mandatory)][string]$Game,
    # The four REL ELFs at their analysis addresses (node tools/rel2elf.mjs --all).
    [Parameter(Mandatory)][string]$Rels,
    [string]$Out = "rust-diff.tsv",
    # A MEM1+MEM2 dump (frontend --dump-ram) to start from, not random memory.
    [string]$Snapshot,
    [int]$Seeds = 40,
    [int]$Jobs = 4,
    # Test only these bodies, printing every call.
    [string]$Only,
    [Nullable[long]]$Seed,
    [switch]$NoBuild
)
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repo "target" }
if (-not $NoBuild) {
    # quick: unwinding panics, so a panicking body fails only itself.
    cargo build --manifest-path (Join-Path $repo "Cargo.toml") --profile quick -p diff-test -j 4
    if ($LASTEXITCODE -ne 0) { throw "build failed" }
}
$run = @("--dol", (Join-Path $Game "sys\main.dol"), "--rels", $Rels, "--seeds", $Seeds, "--jobs", $Jobs)
# Without --out, --only runs in this process and prints every call.
if ($Snapshot) { $run += @("--snapshot", $Snapshot) }
if ($Only) { $run += @("--only", $Only) } else { $run += @("--out", $Out) }
if ($null -ne $Seed) { $run += @("--seed", $Seed) }
& (Join-Path $target "quick\diff-test.exe") @run
exit $LASTEXITCODE
