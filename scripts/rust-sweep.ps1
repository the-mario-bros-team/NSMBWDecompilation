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
# -CaptureParity writes <Out>\parity\<case>.log and <case>.wav after a successful run.
# Completed pairs resume only with matching inputs and setup. Use separate -Out folders for each configuration.
# -MapState supplies one common map checkpoint to both runs. A capture generates <Out>\parity-map.state by default.
# Add -RenderedParity for EFB pixels and renderer identity. -Renderer supplies a default that scene arguments can override.
# -HashEvery controls checkpoint spacing (default 100). -Mode is off, 1, accounted, or direct.
# Off disables opt-in Rust body registration and requests that the opt-in memcpy hook be disabled.
# -SdkHooks supplies the SDK address map for each case, after creating the seed map state.
# -NativeAxPcm16 enables the native AX PCM16 route for each case.
# -NativeAxAdpcm enables the native AX ADPCM route for each case.
# -NativeAxPcm8 enables the native AX PCM8 route for each case.
# -NativeAxCubicSrc enables the native AX cubic source converter for each case.
# -AxRemoteDspCoefficients supplies the Wii Remote AX coefficient image for each case.
# -AxMainDspCoefficients supplies the main AX polyphase coefficient image for each case.
param(
    [Parameter(Mandatory)][string]$Game,
    [Parameter(Mandatory)][string]$Seed,
    [Parameter(Mandatory)][string]$Out,
    [string[]]$Only,
    [string]$Set = '',
    [string]$SetFile = '',
    [int]$Budget = 32,
    [string]$Exe = '',
    [string]$SdkHooks = '',
    [switch]$NativeAxPcm16,
    [switch]$NativeAxAdpcm,
    [switch]$NativeAxPcm8,
    [switch]$NativeAxCubicSrc,
    [string]$AxRemoteDspCoefficients = '',
    [string]$AxMainDspCoefficients = '',
    [string]$Scenes = '',
    [string]$MapState = '',
    [int]$Frames = 1110,
    [switch]$CaptureParity,
    [switch]$RenderedParity,
    [ValidateSet('auto', 'automatic', 'vulkan', 'vk', 'd3d12', 'dx12', 'd3d11', 'dx11')][string]$Renderer,
    [ValidateRange(1, 2147483647)][int]$HashEvery = 100,
    [ValidateSet('off', '1', 'accounted', 'direct')][string]$Mode = '1'
)
$ErrorActionPreference = 'Stop'
if ($RenderedParity -and -not $CaptureParity) { throw '-RenderedParity requires -CaptureParity.' }
. (Join-Path $PSScriptRoot 'replay-parity.ps1')
$repo = Split-Path $PSScriptRoot -Parent
if (-not $Exe) { $Exe = Join-Path $repo 'target\quick\nsmbw-port.exe' }
$Exe = (Resolve-Path -LiteralPath $Exe).ProviderPath
$Game = (Resolve-Path -LiteralPath $Game).ProviderPath
$Seed = (Resolve-Path -LiteralPath $Seed).ProviderPath
if (-not $Scenes) {
    $courses = @(Get-ChildItem -LiteralPath (Join-Path $Game 'files\Stage') -Filter '??-??.arc' |
        ForEach-Object { $_.BaseName })
    if ($Only) {
        $Only = $Only -split ','
        $unknown = @($Only | Where-Object { $courses -notcontains $_ } | Sort-Object -Unique)
        if ($unknown.Count) { throw "Unknown sweep courses: $($unknown -join ', ')." }
        $courses = @($courses | Where-Object { $Only -contains $_ })
    }
}
if ($SdkHooks) { $SdkHooks = (Resolve-Path -LiteralPath $SdkHooks).ProviderPath }
function Resolve-AxCoefficientImage($path, $flag) {
    if (-not $path) { return '' }
    $item = Get-Item -LiteralPath $path
    if ($item.PSIsContainer -or $item.Length -ne 4096) {
        throw "$flag requires a 4096-byte DSP coefficient image."
    }
    return $item.FullName
}
$AxRemoteDspCoefficients = Resolve-AxCoefficientImage $AxRemoteDspCoefficients '-AxRemoteDspCoefficients'
$AxMainDspCoefficients = Resolve-AxCoefficientImage $AxMainDspCoefficients '-AxMainDspCoefficients'
if ($MapState) { $MapState = (Resolve-Path -LiteralPath $MapState).ProviderPath }
$press = Join-Path $repo 'scripts\to-map.press'
$Out = [IO.Directory]::CreateDirectory($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)).FullName
$parity = Join-Path $Out 'parity'
if ($CaptureParity) { [IO.Directory]::CreateDirectory($parity) | Out-Null }

$fileDigests = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
function Get-SweepFileDigest($path, [switch]$Refresh) {
    $resolved = (Resolve-Path -LiteralPath $path).ProviderPath
    if ($Refresh -or -not $fileDigests.ContainsKey($resolved)) {
        $file = [IO.File]::OpenRead($resolved)
        try {
            $hash = [Security.Cryptography.SHA256]::Create()
            try {
                $fileDigests[$resolved] = [BitConverter]::ToString($hash.ComputeHash($file)).Replace('-', '').ToLowerInvariant()
            } finally {
                $hash.Dispose()
            }
        } finally {
            $file.Dispose()
        }
    }
    return $fileDigests[$resolved]
}

function Get-SweepTreeDigest($root, [switch]$Recurse, [switch]$Refresh) {
    $paths = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
    $prefix = $root.TrimEnd([char[]]@('/', '\')) + [IO.Path]::DirectorySeparatorChar
    $directories = [Collections.Generic.Stack[string]]::new()
    $directories.Push($root)
    while ($directories.Count) {
        foreach ($item in (Get-ChildItem -LiteralPath ($directories.Pop()) -Force:$Recurse)) {
            if ($Recurse -and $item.PSIsContainer) {
                if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                    throw "Cannot fingerprint an extracted disc with a directory link: '$($item.FullName)'."
                }
                $directories.Push($item.FullName)
            }
            $relative = $item.FullName.Substring($prefix.Length).Replace('\', '/')
            $paths[$relative] = if ($item.PSIsContainer) { 'directory' } else { Get-SweepFileDigest $item.FullName -Refresh:$Refresh }
        }
    }
    $names = [string[]]@($paths.Keys)
    [Array]::Sort($names, [StringComparer]::Ordinal)
    $records = @(foreach ($name in $names) { @($name, $paths[$name]) -join "`n" })
    return Get-ReplayDigest $records
}

function Get-SweepDiscDigest($path) {
    $path = (Resolve-Path -LiteralPath $path).ProviderPath
    $files = [ordered]@{}
    foreach ($name in 'sys', 'files', 'tmd.bin', 'ticket.bin', 'cert.bin', 'disc-system.bin', 'partition-size.bin', 'bca.bin') {
        $part = Join-Path $path $name
        $item = Get-Item -LiteralPath $part -ErrorAction SilentlyContinue
        if ($item) {
            $files[$name] = if ($item.PSIsContainer) {
                Get-SweepTreeDigest $part -Recurse -Refresh
            } else {
                Get-SweepFileDigest $part -Refresh
            }
        }
    }
    return Get-ReplayDigest $files
}

function Get-GuestEnvironmentDigest {
    $variables = @{}
    foreach ($entry in (Get-ChildItem Env:NSMBW_*)) {
        if ($entry.Name -in 'NSMBW_RUST_BODIES', 'NSMBW_RUST_BODIES_VALIDATE', 'NSMBW_RUST_BODIES_SET', 'NSMBW_RUST_MEMCPY') { continue }
        $variables[$entry.Name] = $entry.Value
    }
    $names = [string[]]@($variables.Keys)
    [Array]::Sort($names, [StringComparer]::Ordinal)
    $ordered = [ordered]@{}
    foreach ($name in $names) { $ordered[$name] = $variables[$name] }
    return Get-ReplayDigest $ordered
}

function Get-CaseInputDigest($argv, $sceneEnvironment) {
    $timeline = @(for ($index = 0; $index -lt $argv.Count; $index++) {
        $option = $argv[$index]
        $option
        if ($option -eq '--game') {
            Get-SweepDiscDigest $argv[++$index]
        } elseif ($option -in '--load-state', '--press-file', '--sdk-hooks',
            '--ax-remote-dsp-coefficients', '--ax-main-dsp-coefficients') {
            Get-SweepFileDigest $argv[++$index] -Refresh
        }
    })
    return Get-ReplayDigest ([ordered]@{
        seed = Get-SweepTreeDigest $Seed -Refresh
        arguments = $timeline
        environment = Get-GuestEnvironmentDigest
        sceneEnvironment = @($sceneEnvironment)
        hashEvery = $HashEvery
        rendered = $RenderedParity.IsPresent
        renderer = if ($RenderedParity -and $Renderer) { $Renderer.ToLowerInvariant() } else { '' }
    })
}

function Assert-SeparateStatePaths($argv) {
    $loadPaths = @($state)
    $savePaths = @()
    for ($index = 0; $index -lt $argv.Count - 1; $index++) {
        if ($argv[$index] -eq '--load-state') {
            $loadPaths += (Resolve-Path -LiteralPath $argv[++$index]).ProviderPath
        } elseif ($argv[$index] -eq '--save-state') {
            $spec = $argv[++$index] -split ':', 2
            if ($spec.Count -eq 2 -and [IO.Path]::IsPathRooted($spec[1])) {
                $existing = Resolve-Path -LiteralPath $spec[1] -ErrorAction SilentlyContinue
                if ($existing) { $savePaths += $existing.ProviderPath }
            }
        }
    }
    foreach ($savePath in $savePaths) {
        if ($loadPaths -contains $savePath) { throw 'A parity capture cannot overwrite its input checkpoint.' }
    }
}

function New-Saves($dir) {
    $save = Join-Path $dir 'saves\nand\title\00010000\534d4e45\data'
    [IO.Directory]::CreateDirectory($save) | Out-Null
    Get-ChildItem -LiteralPath $Seed | ForEach-Object { Copy-Item -LiteralPath $_.FullName $save }
}
function Start-Port($dir, $argv, $log) {
    # ProcessStartInfo.Arguments takes a Windows command line. Encode each word.
    $commandLine = ($argv | ForEach-Object { '"' + ($_ -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"' }) -join ' '
    $start = [Diagnostics.ProcessStartInfo]::new($Exe, $commandLine)
    $start.WorkingDirectory = $dir
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $stdout = [IO.File]::Create($log)
    try {
        $stderr = [IO.File]::Create("$log.err")
        try {
            # Keep the original process handle even if the child exits immediately.
            $p = [Diagnostics.Process]::Start($start)
            try {
                try { $p.PriorityClass = 'BelowNormal' } catch {}
                $outLog = $p.StandardOutput.BaseStream.CopyToAsync($stdout)
                $errLog = $p.StandardError.BaseStream.CopyToAsync($stderr)
                $p.WaitForExit()
                $outLog.GetAwaiter().GetResult()
                $errLog.GetAwaiter().GetResult()
                if (($CaptureParity -or '--sdk-hooks' -in $argv -or '--native-ax-pcm16' -in $argv -or
                    '--native-ax-adpcm' -in $argv -or '--native-ax-pcm8' -in $argv -or
                    '--native-ax-cubic-src' -in $argv -or '--ax-remote-dsp-coefficients' -in $argv -or
                    '--ax-main-dsp-coefficients' -in $argv) -and $p.ExitCode -ne 0) {
                    throw "Port exited with code $($p.ExitCode). See '$log.err'."
                }
            } finally { $p.Dispose() }
        } finally { $stderr.Dispose() }
    } finally { $stdout.Dispose() }
}
function Remove-RunDirectory($dir) {
    if (-not (Test-Path -LiteralPath $dir)) { return }
    $item = Get-Item -LiteralPath $dir -Force
    if (-not $item.PSIsContainer -or $item.Parent.FullName -ne $Out -or
        $item.Name -notlike 'run-*' -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Unexpected sweep run directory '$dir'."
    }
    Remove-Item -LiteralPath $item.FullName -Recurse -Force
}
if ($SetFile) { $Set = (Get-Content -LiteralPath $SetFile -Raw).Trim() }
$state = if ($MapState) { $MapState } else { Join-Path $Out $(if ($CaptureParity) { 'parity-map.state' } else { 'map.state' }) }
if ($CaptureParity) {
    $seedDigest = Get-SweepTreeDigest $Seed
    $exeDigest = Get-SweepFileDigest $Exe
    $setup = [ordered]@{
        exe = $exeDigest
        mode = $Mode.ToLowerInvariant()
        budget = $Budget
        nativeSet = $Set
        sdkHooks = if ($SdkHooks) { Get-SweepFileDigest $SdkHooks } else { '' }
        pcm16 = $NativeAxPcm16.IsPresent
        adpcm = $NativeAxAdpcm.IsPresent
        pcm8 = $NativeAxPcm8.IsPresent
        cubic = $NativeAxCubicSrc.IsPresent
    }
    if ($AxRemoteDspCoefficients) {
        $setup['axRemoteDspCoefficients'] = Get-SweepFileDigest $AxRemoteDspCoefficients
    }
    if ($AxMainDspCoefficients) {
        $setup['axMainDspCoefficients'] = Get-SweepFileDigest $AxMainDspCoefficients
    }
    $setupDigest = Get-ReplayDigest $setup
    if (-not $MapState) {
        $stamp = "$state.inputs"
        $bootstrapDisc = Get-SweepDiscDigest $Game
        $bootstrap = Get-ReplayDigest @('map-6090', $bootstrapDisc, $seedDigest, (Get-SweepFileDigest $press), $exeDigest, (Get-GuestEnvironmentDigest))
        if (Test-Path -LiteralPath $state) {
            if (-not (Test-Path -LiteralPath $stamp) -or
                (Get-Content -LiteralPath $stamp -Raw).Trim() -cne "$bootstrap $(Get-SweepFileDigest $state)") {
                throw "Map checkpoint inputs differ or are incomplete. Use a fresh -Out or supply a common -MapState."
            }
        } elseif (Test-Path -LiteralPath $stamp) {
            throw "Capture map checkpoint is missing. Use a fresh -Out or supply a common -MapState."
        }
    }
}
if (-not $MapState -and -not (Test-Path -LiteralPath $state)) {
    $dir = Join-Path $Out $(if ($CaptureParity) { 'parity-state' } else { 'state' })
    $stateLog = "$dir.log"
    $bootstrapState = $state
    if ($CaptureParity) {
        $dir = Join-Path $Out ('run-bootstrap-' + [guid]::NewGuid().ToString('N'))
        $bootstrapState = Join-Path $dir 'bootstrap.state'
    }
    New-Saves $dir
    Remove-Item Env:NSMBW_RUST_BODIES -ErrorAction SilentlyContinue
    if ($CaptureParity) { Remove-Item Env:NSMBW_RUST_MEMCPY -ErrorAction SilentlyContinue }
    Start-Port $dir @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--press-file', $press, '--save-state', "6090:$bootstrapState", '--frames', '6091') $stateLog
    if (-not (Test-Path -LiteralPath $bootstrapState)) { throw "No map state. See '$stateLog'." }
    if ($CaptureParity) {
        if ((Get-SweepDiscDigest $Game) -cne $bootstrapDisc) {
            throw 'Extracted disc changed while creating the map checkpoint.'
        }
        $stateDigest = Get-SweepFileDigest $bootstrapState
        [IO.File]::Move($bootstrapState, $state)
        Set-Content -LiteralPath $stamp -Value "$bootstrap $stateDigest" -Encoding ascii
        Remove-RunDirectory $dir
    }
}
$env:NSMBW_RUST_MEMCPY = if ($Mode -eq 'off') { '0' } else { '1' }
$env:NSMBW_RUST_BODIES = $Mode.ToLowerInvariant()
$env:NSMBW_RUST_BODIES_VALIDATE = "$Budget"
$env:NSMBW_RUST_BODIES_SET = $Set
$moves = @('6250:down+1:900') + (0..21 | ForEach-Object { "$(6260 + 40 * $_):2:20" })
$summary = Join-Path $Out $(if ($CaptureParity) { 'parity-summary.txt' } else { 'summary.txt' })
function Assert-NativeAxReports($log) {
    if ($NativeAxPcm16) { $null = Read-NativeAxBlocks $log 'PCM16' }
    if ($NativeAxAdpcm) { $null = Read-NativeAxBlocks $log 'ADPCM' }
    if ($NativeAxPcm8) { $null = Read-NativeAxBlocks $log 'PCM8' }
    if ($NativeAxCubicSrc) { $null = Read-NativeAxBlocks $log 'cubic SRC' }
    if ($AxRemoteDspCoefficients) { $null = Read-NativeAxBlocks $log 'remote SRC' }
    if ($AxMainDspCoefficients) { $null = Read-NativeAxBlocks $log 'polyphase SRC' }
}
function Assert-ParityCapture($log, $wav) {
    $ram = Read-ReplayHashes $log 'RAM'
    if ($RenderedParity) {
        $null = Read-ReplayHashes $log 'EFB' $ram
        $null = Read-ReplayHashes $log 'XFB' $ram
        $null = Read-ReplayRenderer $log
    } else {
        $null = Read-ReplayHashes $log 'GX' $ram
    }
    $pcm = Read-ReplayPcm $wav
    Assert-NativeAxReports $log
    return $pcm
}
function Test-RunComplete($name, $inputDigest) {
    if ($name -notmatch '^[a-z0-9][a-z0-9._-]*$') { throw "Invalid sweep case name '$name'." }
    if (-not $CaptureParity) {
        $complete = (Test-Path -LiteralPath $summary) -and
            (Select-String -LiteralPath $summary -Pattern "^$([regex]::Escape($name)): " -Quiet)
        if ($complete) { Assert-NativeAxReports (Join-Path $Out "$name.log") }
        return $complete
    }
    $log = Join-Path $parity "$name.log"
    $wav = Join-Path $parity "$name.wav"
    $hasLog = Test-Path -LiteralPath $log
    $hasWav = Test-Path -LiteralPath $wav
    if ($hasLog -ne $hasWav) { throw "Incomplete existing capture for '$name' in '$parity'." }
    if (-not $hasLog) { return $false }
    $proof = Read-ReplayProof $log $true
    if ($proof.inputs -cne $inputDigest -or $proof.setup -cne $setupDigest) {
        throw "Existing capture for '$name' has different replay inputs or setup. Use a fresh -Out."
    }
    $pcm = Assert-ParityCapture $log $wav
    Assert-ReplayPcmReceipt $log $pcm $true
    return $true
}
function Invoke-SweepCase($name, $argv, $sceneEnvironment = @()) {
    $caseArguments = @($argv)
    $inputDigest = if ($CaptureParity) { Get-CaseInputDigest $caseArguments $sceneEnvironment }
    if (Test-RunComplete $name $inputDigest) { return }
    $dir = Join-Path $Out "run-$name"
    $log = Join-Path $Out "$name.log"
    if ($SdkHooks) { $argv += @('--sdk-hooks', $SdkHooks) }
    if ($NativeAxPcm16) { $argv += '--native-ax-pcm16' }
    if ($NativeAxAdpcm) { $argv += '--native-ax-adpcm' }
    if ($NativeAxPcm8) { $argv += '--native-ax-pcm8' }
    if ($NativeAxCubicSrc) { $argv += '--native-ax-cubic-src' }
    if ($AxRemoteDspCoefficients) { $argv += @('--ax-remote-dsp-coefficients', $AxRemoteDspCoefficients) }
    if ($AxMainDspCoefficients) { $argv += @('--ax-main-dsp-coefficients', $AxMainDspCoefficients) }
    if ($CaptureParity) {
        Assert-SeparateStatePaths $caseArguments
        $dir += '-' + [guid]::NewGuid().ToString('N')
        $log = Join-Path $dir 'capture.log'
        $wav = Join-Path $dir 'capture.wav'
        if ($RenderedParity -and $Renderer) {
            # The frontend uses the last --renderer option.
            $argv = @('--renderer', $Renderer.ToLowerInvariant()) + $argv
        }
        $hashFlag = if ($RenderedParity) { '--hash-efb' } else { '--hash-gx' }
        $argv += @('--hash-every', "$HashEvery", $hashFlag, '--wav', $wav)
    } else {
        Remove-RunDirectory $dir
    }
    New-Saves $dir
    Start-Port $dir $argv $log
    Get-Content -LiteralPath "$log.err" | Add-Content -LiteralPath $log
    if ($CaptureParity) {
        $pcm = Assert-ParityCapture $log $wav
        if ((Get-CaseInputDigest $caseArguments $sceneEnvironment) -cne $inputDigest) {
            throw "Replay inputs changed while capturing '$name'."
        }
        if ($SdkHooks -and (Get-SweepFileDigest $SdkHooks -Refresh) -cne $setup['sdkHooks']) {
            throw "The SDK hook map changed while capturing '$name'."
        }
        if ($AxRemoteDspCoefficients -and
            (Get-SweepFileDigest $AxRemoteDspCoefficients -Refresh) -cne $setup['axRemoteDspCoefficients']) {
            throw "The AX coefficient image changed while capturing '$name'."
        }
        if ($AxMainDspCoefficients -and
            (Get-SweepFileDigest $AxMainDspCoefficients -Refresh) -cne $setup['axMainDspCoefficients']) {
            throw "The main AX coefficient image changed while capturing '$name'."
        }
        if ((Read-ReplayProof $log) -or (Read-ReplayPcmReceipt $log)) {
            throw "Port output already contains replay proof markers in '$log'."
        }
        Add-Content -LiteralPath $log -Value @(
            "replay inputs v1: $inputDigest",
            "replay setup v1: $setupDigest",
            "replay pcm v1: frames=$($pcm.Frames) sha256=$($pcm.Digest)"
        )
        $publishedLog = Join-Path $parity "$name.log"
        $publishedWav = Join-Path $parity "$name.wav"
        [IO.File]::Move($wav, $publishedWav)
        try {
            [IO.File]::Move($log, $publishedLog)
        } catch {
            try { [IO.File]::Move($publishedWav, $wav) }
            catch { Write-Warning "Could not move '$publishedWav' back to staging." }
            throw
        }
        $log = $publishedLog
    } else {
        Assert-NativeAxReports $log
        Remove-Item -LiteralPath "$log.err"
    }
    Remove-RunDirectory $dir
    $tot = (Select-String -LiteralPath $log -Pattern '^native bodies:' | Select-Object -Last 1).Line
    if ($CaptureParity -and -not $tot) { $tot = 'captured parity' }
    "{0}: {1}" -f $name, $tot | Add-Content -Encoding utf8 -LiteralPath $summary
    "{0}: {1}" -f $name, $tot
}
if ($Scenes) {
    foreach ($line in Get-Content -LiteralPath $Scenes) {
        $words = @(foreach ($token in [regex]::Matches($line, '#.*$|(?:[^\s"#]+|"[^"]*")+')) {
            if ($token.Value.StartsWith('#')) { break }
            $token.Value.Replace('"', '')
        })
        if (-not $words.Count) { continue }
        if ($words.Count -lt 2) { throw "Expected a name and kind on scene line '$line'." }
        $name, $kind, $rest = $words[0], $words[1], @($words | Select-Object -Skip 2)
        $envs = @($rest | Where-Object { $_ -like 'env:*' })
        $args2 = @(foreach ($word in $rest) {
            if ($word -like 'env:*') { continue }
            if ($word -match '^<repo>[/\\]') { Join-Path $repo $word.Substring(7) }
            else { $word }
        })
        $a = @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--watch-player')
        if ($kind -ne 'fresh') { $a += @('--press-file', $press) }
        if ($kind -eq 'map') {
            $a += @('--load-state', $state, '--frames', "$Frames")
            foreach ($m in $moves) { $a += @('--press', $m) }
        } elseif ($kind -notin @('boot', 'fresh')) { throw "scene ${name}: kind is boot, fresh or map, not $kind" }
        $a += $args2
        $previous = @{}
        try {
            foreach ($e in $envs) {
                $k, $v = $e.Substring(4) -split '=', 2
                if (-not $previous.ContainsKey($k)) { $previous[$k] = [Environment]::GetEnvironmentVariable($k) }
                [Environment]::SetEnvironmentVariable($k, $v)
            }
            Invoke-SweepCase $name $a $envs
        } finally {
            foreach ($k in $previous.Keys) { [Environment]::SetEnvironmentVariable($k, $previous[$k]) }
        }
    }
    return
}
foreach ($c in $courses) {
    $a = @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio', '--load-state', $state, '--press-file', $press, '--course', $c, '--watch-player', '--frames', "$Frames")
    foreach ($m in $moves) { $a += @('--press', $m) }
    Invoke-SweepCase $c $a
}
