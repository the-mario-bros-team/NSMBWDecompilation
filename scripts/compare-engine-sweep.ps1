# Compare paired .log and .wav captures for every course and scene in a reference sweep.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Baseline,
    [Parameter(Mandatory)][string]$Candidate,
    [switch]$CompareEfb,
    [switch]$CompareXfb,
    [switch]$RequireSameInputs,
    [switch]$RequireSwitchedBaseline,
    [switch]$RequireTitleSaveParity,
    [string]$ExpectedCases,
    [string]$ExpectedE1StreamBinding,
    [switch]$RequireSdkCoverage,
    [string]$ExpectedSdkHooks,
    [switch]$RequireNativeGxModelCoverage,
    [switch]$RequireNativeGxLayoutCoverage,
    [switch]$RequireNativeAxCoverage,
    [switch]$RequireNativeAxAdpcmCoverage,
    [switch]$RequireNativeAxPcm8Coverage,
    [switch]$RequireNativeAxCubicSrcCoverage,
    [switch]$RequireNativeAxRemoteSrcCoverage,
    [switch]$RequireNativeAxPolyphaseSrcCoverage
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'replay-parity.ps1')

function Get-SweepCaptures($Directory) {
    $cases = @{}
    foreach ($file in Get-ChildItem -LiteralPath $Directory -File) {
        $kind = $file.Extension.ToLowerInvariant()
        if ($kind -notin '.log', '.wav') { continue }
        $name = $file.BaseName
        if (-not $cases.ContainsKey($name)) { $cases[$name] = @{} }
        if ($cases[$name].ContainsKey($kind)) {
            throw "Duplicate $kind capture for '$name' in '$Directory'."
        }
        $cases[$name][$kind] = $file.FullName
    }
    return $cases
}

function Assert-ExpectedSweepCases($Path, $ReferenceCases, $CandidateCases) {
    $expected = @{}
    foreach ($line in Get-Content -LiteralPath $Path) {
        $name = ($line -split '#', 2)[0].Trim()
        if (-not $name) { continue }
        if ($name -notmatch '^[a-z0-9][a-z0-9._-]*$') { throw "Invalid expected sweep case '$name'." }
        if ($expected.ContainsKey($name)) { throw "Duplicate expected sweep case '$name'." }
        $expected[$name] = $true
    }
    if ($expected.Count -eq 0) { throw 'The expected sweep case list is empty.' }
    foreach ($name in ($expected.Keys | Sort-Object)) {
        $missing = @(
            if (-not $ReferenceCases.ContainsKey($name)) { 'reference' }
            if (-not $CandidateCases.ContainsKey($name)) { 'candidate' }
        )
        if ($missing.Count) { throw "Missing required case '$name' in $($missing -join ' and ') captures." }
    }
    $captured = @($ReferenceCases.Keys) + @($CandidateCases.Keys)
    foreach ($name in ($captured | Sort-Object -Unique)) {
        if (-not $expected.ContainsKey($name)) { throw "Unexpected sweep case '$name'." }
    }
}

function Read-ExpectedSdkProfile($Path) {
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Path).ProviderPath)
    $text = [Text.Encoding]::UTF8.GetString($bytes).TrimStart([char]0xfeff)
    $addresses = @([regex]::Matches($text, '(?im)^[^\S\r\n]*(0x[0-9a-f]{8})[^\S\r\n]+') | ForEach-Object {
        $_.Groups[1].Value.ToLowerInvariant()
    })
    if ($addresses.Count -eq 0) { throw "Expected SDK profile '$Path' has no hook addresses." }
    return @{ Hash = (Get-ReplayBytesDigest $bytes); Addresses = $addresses }
}

function Read-SdkCoverage($Path, [switch]$Reference) {
    $hooks = @{}
    $bodies = @{}
    $profileHashes = @()
    # The SDK report includes nested Rust variants such as GxRegisters(GeneralMode(NumTexGens)).
    $variant = '[A-Za-z][A-Za-z0-9]*'
    $operation = "$variant(?:\($variant(?:\($variant\))?\))?"
    $modes = @(foreach ($line in Get-Content -LiteralPath $Path) {
        if ($line.StartsWith('sdk hook mode:')) {
            $line
        } elseif ($line.StartsWith('sdk profile sha256:')) {
            if ($line -cnotmatch '^sdk profile sha256: ([0-9a-f]{64})$') {
                throw "malformed SDK profile SHA-256 '$line'."
            }
            $profileHashes += $Matches[1]
        } elseif ($line.StartsWith('sdk hook ')) {
            if ($line -cnotmatch "^sdk hook (0x[0-9a-f]{8}): ($operation)$") {
                throw "malformed SDK hook declaration '$line'."
            }
            $address = $Matches[1]
            if ($hooks.ContainsKey($address)) { throw "duplicate SDK hook $address." }
            $hooks[$address] = $Matches[2]
        } elseif ($line.StartsWith('native body ')) {
            if ($line -cnotmatch '^native body (0x[0-9a-f]{8}): validated=([0-9]+) failed=([0-9]+) inconclusive=[0-9]+$') {
                throw "malformed native body report '$line'."
            }
            $address = $Matches[1]
            if ($bodies.ContainsKey($address)) { throw "duplicate native body report for $address." }
            $bodies[$address] = @{ Validated = [uint64]$Matches[2]; Failed = [uint64]$Matches[3] }
        }
    })
    if ($Reference) {
        if (($modes.Count -or $hooks.Count -or $profileHashes.Count) -and
            ($modes.Count -ne 1 -or $modes[0] -cnotmatch '^sdk hook mode: (accounted|direct|lockstep)$' -or
                $hooks.Count -eq 0)) {
            throw 'expected one SDK hook mode and declarations in the reference log.'
        }
    } else {
        if ($modes.Count -ne 1 -or $modes[0] -cne 'sdk hook mode: accounted') {
            throw 'expected one accounted SDK hook mode in the candidate log.'
        }
        if ($hooks.Count -eq 0) { throw 'no SDK hook declarations in the candidate log.' }
    }
    return @{ Hooks = $hooks; Bodies = $bodies; ProfileHashes = $profileHashes; Mode = $modes[0] }
}

function Assert-SdkCoverage($Reference, $Captures, $ExpectedProfile) {
    $manifest = $null
    $validated = @{}
    foreach ($case in ($Captures.Keys | Sort-Object)) {
        try { $report = Read-SdkCoverage $Captures[$case]['.log'] }
        catch { throw "${case}: $_" }
        try { $referenceReport = Read-SdkCoverage $Reference[$case]['.log'] -Reference }
        catch { throw "${case}: reference SDK coverage: $_" }
        $hooks = $report.Hooks
        if ($ExpectedProfile) {
            if ($report.ProfileHashes.Count -ne 1) { throw "${case}: expected one SDK profile SHA-256." }
            if ($report.ProfileHashes[0] -cne $ExpectedProfile.Hash) {
                throw "${case}: SDK profile SHA-256 differs from the expected file."
            }
            $different = @(Compare-Object $ExpectedProfile.Addresses @($hooks.Keys) |
                Select-Object -ExpandProperty InputObject | Sort-Object)
            if ($different.Count) {
                throw "${case}: expected SDK profile addresses differ from the log ($($different -join ', '))."
            }
        }
        $current = ($hooks.Keys | Sort-Object | ForEach-Object { "$_ $($hooks[$_])" }) -join "`n"
        if ($null -eq $manifest) {
            $manifest = $current
            foreach ($address in $hooks.Keys) { $validated[$address] = $false }
        } elseif ($current -cne $manifest) {
            throw "${case}: SDK hook map differs across the candidate cases."
        }
        foreach ($address in ($hooks.Keys | Sort-Object)) {
            if ($referenceReport.Hooks.ContainsKey($address)) {
                $referenceBody = $referenceReport.Bodies[$address]
                if ($referenceReport.Mode -ceq 'sdk hook mode: direct') {
                    throw "${case}: reference SDK hook $address uses direct mode without validation counts."
                }
                if ($referenceBody.Failed -gt 0) {
                    throw "${case}: reference SDK hook $address failed $($referenceBody.Failed) checks."
                }
                if ($referenceReport.Mode -ceq 'sdk hook mode: accounted' -and $referenceBody.Validated -gt 0) {
                    throw "${case}: reference SDK hook $address executed $($referenceBody.Validated) times."
                }
            } elseif ($address -ceq '0x802e1ab4' -and $hooks[$address] -ceq 'Libc(Strcmp)') {
                # The E1 interpreter's implicit strcmp is bypassed by an explicit map entry.
                throw "${case}: reference SDK hook $address must suppress the legacy strcmp replacement."
            }
            $body = $report.Bodies[$address]
            if ($null -eq $body) { continue }
            if ($body.Failed -ne 0) { throw "${case}: SDK hook $address failed $($body.Failed) checks." }
            if ($body.Validated -gt 0) { $validated[$address] = $true }
        }
    }
    $missing = @($validated.Keys | Where-Object { -not $validated[$_] } | Sort-Object)
    if ($missing.Count) { throw "SDK hook addresses $($missing -join ', ') never validated." }
    "PASS: SDK hook coverage $($validated.Count)/$($validated.Count)"
}

function Read-SwitchedGameBodyReport($Path) {
    $reports = @(Select-String -LiteralPath $Path -Pattern '^native game bodies')
    if ($reports.Count -ne 1 -or
        $reports[0].Line -cnotmatch '^native game bodies v1: mode=accounted profile=([0-9a-f]{64}) budget=([0-9]+) validated=([0-9]+) failed=([0-9]+)$') {
        throw 'expected one accounted native game-body report.'
    }
    return @{
        Profile = $Matches[1]
        Budget = [uint32]$Matches[2]
        Validated = [uint64]$Matches[3]
        Failed = [uint64]$Matches[4]
    }
}

function Assert-SwitchedBaseline($Reference, $Candidate) {
    $sides = [ordered]@{ reference = $Reference; candidate = $Candidate }
    $executed = @{ reference = $false; candidate = $false }
    $profile = $null
    $budget = 0
    foreach ($case in ($Reference.Keys | Sort-Object)) {
        foreach ($side in $sides.Keys) {
            try { $report = Read-SwitchedGameBodyReport $sides[$side][$case]['.log'] }
            catch { throw "${case}: $side $_" }
            if ($report.Budget -eq 0) { throw "${case}: $side native game-body budget is zero." }
            if ($report.Failed -ne 0) { throw "${case}: $side native game-body checks failed ($($report.Failed))." }
            if ($null -eq $profile) {
                $profile = $report.Profile
                $budget = $report.Budget
            } elseif ($report.Profile -cne $profile -or $report.Budget -ne $budget) {
                throw "${case}: $side game-body profile or budget differs."
            }
            if ($report.Validated -gt 0) { $executed[$side] = $true }
        }
    }
    foreach ($side in $sides.Keys) {
        if (-not $executed[$side]) { throw "$side sweep contains no validated native game-body calls." }
    }
    'PASS: switched game bodies exercised in the reference and candidate sweeps'
}

function Read-NativeGxReplacementCount($Path, $Kind) {
    $prefix = "^native GX ${Kind}:"
    $reports = @(Select-String -LiteralPath $Path -Pattern $prefix)
    $replacements = [uint64]0
    if ($reports.Count -ne 1 -or $reports[0].Line -cnotmatch ($prefix + ' replacements=([0-9]+)$') -or
        -not [uint64]::TryParse($Matches[1], [ref]$replacements)) {
        throw "Expected one native GX $Kind replacement count in '$Path'."
    }
    return $replacements
}

function Test-SampledGxCoverage($Path, $Kind, [uint64]$Remaining) {
    $hashes = $null
    $seen = @{}
    $prefix = "^native GX $Kind at field"
    foreach ($report in (Select-String -LiteralPath $Path -Pattern $prefix)) {
        $field = 0L
        $count = [uint64]0
        if ($report.Line -cnotmatch ($prefix + ' ([0-9]+): replacements=([0-9]+)$') -or
            -not [long]::TryParse($Matches[1], [ref]$field) -or
            -not [uint64]::TryParse($Matches[2], [ref]$count) -or $count -eq 0) {
            throw "Malformed GX $Kind replacement field report in '$Path'."
        }
        if ($seen.ContainsKey($field)) { throw "Duplicate GX $Kind replacement field $field." }
        if ($count -gt $Remaining) { throw "GX $Kind field counts exceed the run total." }
        if ($null -eq $hashes) { $hashes = Read-ReplayHashes $Path 'EFB' }
        if (-not $hashes.ContainsKey($field)) { throw "Uncompared GX $Kind replacement field $field." }
        $seen[$field] = $true
        $Remaining -= $count
    }
    return ($seen.Count -gt 0)
}

try {
    $baselineDir = Get-Item -LiteralPath $Baseline
    $candidateDir = Get-Item -LiteralPath $Candidate
    if (-not ($baselineDir -is [IO.DirectoryInfo] -and $candidateDir -is [IO.DirectoryInfo])) {
        throw 'Both sweep paths must be directories.'
    }
    if ($baselineDir.FullName -eq $candidateDir.FullName) {
        throw 'Specify separate reference and candidate captures.'
    }
    $reference = Get-SweepCaptures $baselineDir.FullName
    $captures = Get-SweepCaptures $candidateDir.FullName
    if ($reference.Count -eq 0) { throw 'Reference sweep has no captures.' }
    if ($ExpectedCases) { Assert-ExpectedSweepCases $ExpectedCases $reference $captures }
} catch {
    "FAIL: $_"
    exit 1
}

$hasCaseMismatch = $false
foreach ($case in ($reference.Keys | Sort-Object)) {
    if (-not $captures.ContainsKey($case)) {
        "Missing candidate case '$case'."
        $hasCaseMismatch = $true
    }
}
foreach ($case in ($captures.Keys | Sort-Object)) {
    if (-not $reference.ContainsKey($case)) {
        "Unexpected candidate case '$case'."
        $hasCaseMismatch = $true
    }
}
if ($hasCaseMismatch) { exit 1 }

$gate = Join-Path $PSScriptRoot 'rust-gate.ps1'
$axRoutes = @()
if ($RequireNativeAxCoverage) { $axRoutes += 'PCM16' }
if ($RequireNativeAxAdpcmCoverage) { $axRoutes += 'ADPCM' }
if ($RequireNativeAxPcm8Coverage) { $axRoutes += 'PCM8' }
if ($RequireNativeAxCubicSrcCoverage) { $axRoutes += 'cubic SRC' }
if ($RequireNativeAxRemoteSrcCoverage) { $axRoutes += 'remote SRC' }
if ($RequireNativeAxPolyphaseSrcCoverage) { $axRoutes += 'polyphase SRC' }
$requireInputs = $RequireSameInputs -or $RequireSwitchedBaseline -or $RequireTitleSaveParity -or $ExpectedE1StreamBinding
$requirePcmReceipt = $requireInputs -or $axRoutes.Count -gt 0
$graphics = @{
    CompareEfb = [bool]$CompareEfb
    CompareXfb = [bool]$CompareXfb
    CompareGx = -not ($CompareEfb -or $CompareXfb)
}
$passed = 0
$titleSaveChanges = 0
$referenceSetup = $null
$candidateSetup = $null
foreach ($case in ($reference.Keys | Sort-Object)) {
    $want = $reference[$case]
    $got = $captures[$case]
    if (-not ($want['.log'] -and $got['.log'])) {
        "{0}: FAIL: missing replay log." -f $case
        continue
    }
    if (-not ($want['.wav'] -and $got['.wav'])) {
        "{0}: FAIL: missing PCM WAV capture." -f $case
        continue
    }
    try {
        $saveChanged = $false
        $referenceProof = Read-ReplayProof $want['.log'] $requireInputs
        $candidateProof = Read-ReplayProof $got['.log'] $requireInputs
        if ($referenceProof -and $candidateProof) {
            if ($referenceProof.inputs -cne $candidateProof.inputs) { throw 'replay inputs differ.' }
            if ($referenceSetup -and $referenceSetup -cne $referenceProof.setup) { throw 'reference capture setup differs across cases.' }
            if ($candidateSetup -and $candidateSetup -cne $candidateProof.setup) { throw 'candidate capture setup differs across cases.' }
            $referenceSetup = $referenceProof.setup
            $candidateSetup = $candidateProof.setup
            "${case}: PASS: matching replay inputs"
        }
        if ($RequireTitleSaveParity) {
            $referenceSave = Read-ReplayTitleSaveReceipt $want['.log'] $true
            $candidateSave = Read-ReplayTitleSaveReceipt $got['.log'] $true
            if ($referenceSave.Initial -cne $candidateSave.Initial) { throw 'initial title save files differ.' }
            if ($referenceSave.Final -cne $candidateSave.Final) { throw 'persisted title save files differ.' }
            $saveChanged = $candidateSave.Initial -cne $candidateSave.Final
        }
    } catch {
        "${case}: FAIL: $_"
        continue
    }
    $result = & $gate -BaselineLog $want['.log'] -CandidateLog $got['.log'] -BaselineWav $want['.wav'] -CandidateWav $got['.wav'] -RequirePcmReceipt:$requirePcmReceipt @graphics
    if ($LASTEXITCODE -eq 0) {
        $passed++
        if ($saveChanged) { $titleSaveChanges++ }
    }
    $result | ForEach-Object { '{0}: {1}' -f $case, $_ }
}
$allPassed = $passed -eq $reference.Count
"{0}: {1}/{2} cases" -f $(if ($allPassed) { 'PASS' } else { 'FAIL' }), $passed, $reference.Count
if (-not $allPassed) { exit 1 }
if ($RequireTitleSaveParity) {
    if ($titleSaveChanges -eq 0) { 'FAIL: no matched case changed title save files.'; exit 1 }
    "PASS: title save files changed and matched in $titleSaveChanges/$($reference.Count) cases"
}
if ($RequireSwitchedBaseline) {
    try { Assert-SwitchedBaseline $reference $captures }
    catch { "FAIL: $_"; exit 1 }
}
if ($ExpectedE1StreamBinding) {
    try {
        if ($ExpectedE1StreamBinding -cnotmatch '^([a-z0-9][a-z0-9._-]*):([0-9a-f]{64}):([12]):([1-9][0-9]{0,4})$') {
            throw '-ExpectedE1StreamBinding must be scene:sha256:calls:bytes.'
        }
        $streamCase = $Matches[1]
        $expectedStream = @{ Digest = $Matches[2]; Calls = [int]$Matches[3]; Bytes = [int]$Matches[4] }
        if ($streamCase -cnotin $reference.Keys) { throw "E1 stream binding scene '$streamCase' is missing." }
        foreach ($case in ($reference.Keys | Sort-Object)) {
            try { Assert-E1StreamCapture $reference[$case]['.log'] $null }
            catch { throw "${case}: Reference $_" }
            try {
                Assert-E1StreamCapture $captures[$case]['.log'] $(if ($case -ceq $streamCase) { $expectedStream })
            } catch { throw "${case}: Candidate $_" }
        }
        "${streamCase}: PASS: E1 stream binding committed $($expectedStream.Calls) calls and $($expectedStream.Bytes) bytes"
    } catch {
        "FAIL: $_"
        exit 1
    }
}
if ($RequireSdkCoverage -or $ExpectedSdkHooks) {
    try {
        $expectedProfile = if ($ExpectedSdkHooks) { Read-ExpectedSdkProfile $ExpectedSdkHooks }
        Assert-SdkCoverage $reference $captures $expectedProfile
    }
    catch { "FAIL: $_"; exit 1 }
}
$gxKinds = @()
if ($RequireNativeGxModelCoverage) { $gxKinds += 'model' }
if ($RequireNativeGxLayoutCoverage) { $gxKinds += 'layout' }
foreach ($kind in $gxKinds) {
    try {
        if ($CompareXfb -and -not $CompareEfb) {
            throw "Rendered GX $kind replacement coverage requires -CompareEfb. XFB can retain an earlier field."
        }
        $exercised = 0
        foreach ($case in ($captures.Keys | Sort-Object)) {
            $referenceLog = $reference[$case]['.log']
            try {
                if ((Read-NativeGxReplacementCount $referenceLog $kind) -ne 0) {
                    throw "Native GX $kind replacement count must be zero."
                }
                $null = Test-SampledGxCoverage $referenceLog $kind 0
            } catch {
                throw "${case}: Reference GX coverage: $_"
            }
            $log = $captures[$case]['.log']
            try {
                $replacements = Read-NativeGxReplacementCount $log $kind
                if ($CompareEfb) {
                    if (Test-SampledGxCoverage $log $kind $replacements) { $exercised++ }
                } elseif ($replacements -gt 0) {
                    $exercised++
                }
            } catch {
                throw "${case}: $_"
            }
        }
        if ($CompareEfb) {
            if ($exercised -eq 0) {
                throw "No candidate case exercised native GX $kind replacement in a compared rendered field."
            }
            "PASS: native GX $kind replacement exercised in compared rendered fields in $exercised/$($captures.Count) cases"
        } else {
            if ($exercised -eq 0) { throw "No candidate case exercised native GX $kind replacement." }
            "PASS: native GX $kind replacement exercised in $exercised/$($captures.Count) cases"
        }
    } catch {
        "FAIL: $_"
        exit 1
    }
}
foreach ($route in $axRoutes) {
    try {
        $exercised = 0
        foreach ($case in ($captures.Keys | Sort-Object)) {
            try {
                if ((Read-NativeAxBlocks $reference[$case]['.log'] $route $false) -ne 0) {
                    throw "Native AX $route must be unexercised."
                }
            } catch {
                throw "${case}: Reference AX coverage: $_"
            }
            if ((Read-NativeAxBlocks $captures[$case]['.log'] $route) -gt 0) { $exercised++ }
        }
        if ($exercised -eq 0) { throw "No candidate case exercised native AX $route." }
        "PASS: native AX $route exercised in $exercised/$($captures.Count) cases"
    } catch {
        "FAIL: $_"
        exit 1
    }
}
exit 0
