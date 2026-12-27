# Run the live GX scene set on Vulkan, Direct3D 11, and Direct3D 12, one replay at a time.
# Build the port with cargo build --locked --profile quick -p frontend, or pass -Exe.
# -Game is an extracted SMNE01 revision 1 disc. -Seed is the title's data directory.
# Example: .\scripts\gpu-parity.ps1 -Game D:\game -Seed D:\seed -Out D:\gpu-parity
# Use -Scene tower,castle to repeat specific rows. Each invocation keeps its own logs.
param(
    [Parameter(Mandatory)][string]$Game,
    [Parameter(Mandatory)][string]$Seed,
    [Parameter(Mandatory)][string]$Out,
    [string]$Exe,
    [string[]]$Scene = @()
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'replay-parity.ps1')

$scenes = [ordered]@{
    'tower'       = @('a.txt', 'e05-06-22-a1-e1')
    'castle'      = @('b.txt', 'e08-05-24-a1-e0')
    'airship'     = @('a.txt', 'e07-04-38-a0-e6')
    'bowser'      = @('f.txt', 'f-koopa-8-24-a3')
    'underwater'  = @('b.txt', 'e06-04-04-a1-e7')
    'ice'         = @('a.txt', 'e03-03-03-a2-e0')
    'lava'        = @('b.txt', 'e28-08-05-a0-e1')
    'toad-house'  = @('a.txt', 'e11-01-26-a1-e0')
    'credits'     = @('e.txt', 'staff-roll')
    'world-map'   = @('c.txt', 'wm-4')
    'larry'       = @('check.txt', 'check-larry')
    'ghost-house' = @('b.txt', 'e16-04-21-a2-e0')
    'world-1-1'   = $null
}
$renderers = [ordered]@{ vulkan = 'Vulkan'; d3d11 = 'Direct3D 11'; d3d12 = 'Direct3D 12' }
$streams = @('RAM', 'GX', 'EFB', 'XFB')
foreach ($name in $Scene) {
    if (!$scenes.Contains($name)) { throw "Unknown GPU parity scene '$name'. Available: $($scenes.Keys -join ', ')." }
}
$names = @($scenes.Keys | Where-Object { !$Scene.Count -or $_ -in $Scene })

$repo = Split-Path $PSScriptRoot -Parent
if (!$Exe) { $Exe = Join-Path $repo 'target\quick\nsmbw-port.exe' }
$Exe = (Resolve-Path -LiteralPath $Exe).ProviderPath
$Game = (Resolve-Path -LiteralPath $Game).ProviderPath
$Seed = (Resolve-Path -LiteralPath $Seed).ProviderPath
$outPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
$run = Join-Path $outPath "gpu-parity-$([guid]::NewGuid().ToString('N'))"
if ($run.StartsWith($Seed.TrimEnd('\', '/') + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw '-Out must be outside the seed directory.'
}
$seedCopy = Join-Path $run 'seed'
$state = Join-Path $run 'map-6090.state'
$mapFrame = 6090
$hashEvery = 100
$mapPress = Join-Path $PSScriptRoot 'to-map.press'
$baseArgs = @('--game', $Game, '--interpreter', '--headless', '--unpaced', '--no-audio')

function Copy-Seed($Source, $Destination) {
    [IO.Directory]::CreateDirectory($Destination) | Out-Null
    foreach ($item in Get-ChildItem -LiteralPath $Source -Force) {
        Copy-Item -LiteralPath $item.FullName -Destination $Destination -Recurse -Force
    }
}

function Invoke-Replay($Directory, $ReplayArgs) {
    Copy-Seed $seedCopy (Join-Path $Directory 'saves\nand\title\00010000\534d4e45\data')
    Push-Location -LiteralPath $Directory
    $previous = $ErrorActionPreference
    try {
        # The port can write diagnostics to stderr on a successful run.
        $ErrorActionPreference = 'Continue'
        & $Exe @ReplayArgs 1> replay.log 2> replay.err
        $code = $LASTEXITCODE
        Set-Content -LiteralPath 'replay.exit' -Value $code
        if ($code -ne 0) { throw "Port exited $code. See $(Join-Path $Directory 'replay.err')." }
    } finally {
        $ErrorActionPreference = $previous
        Pop-Location
    }
}

function Read-Scene($Name) {
    if ($Name -eq 'world-1-1') {
        return @{ Start = 0; Frames = 9700; Args = @('--press-file', (Join-Path $PSScriptRoot '1-1.press')); Course = '' }
    }
    $file, $entry = $scenes[$Name]
    $path = Join-Path $PSScriptRoot "scenes\$file"
    $rows = @(Select-String -LiteralPath $path -Pattern ('^' + [regex]::Escape($entry) + '\s'))
    if ($rows.Count -ne 1) { throw "Expected one scene '$entry' in '$file'." }
    $tokens = @(foreach ($token in [regex]::Matches($rows[0].Line, '#.*$|(?:[^\s"#]+|"[^"]*")+')) {
        if ($token.Value.StartsWith('#')) { break }
        $word = $token.Value.Replace('"', '')
        if ($word -match '^<repo>[/\\]') { Join-Path $repo $word.Substring(7) } else { $word }
    })
    if ($tokens[1] -ne 'map') { throw "Expected a map scene for '$entry'." }
    $argsFromList = @($tokens | Select-Object -Skip 2)
    $courseIndex = [Array]::IndexOf($argsFromList, '--course')
    if ($courseIndex -lt 0 -or $argsFromList[$courseIndex + 1] -notmatch '^([0-9]+)-([0-9]+)') {
        throw "Expected a course for '$entry'."
    }
    $course = '{0:00}-{1:00}' -f [int]$Matches[1], [int]$Matches[2]
    $framesIndex = [Array]::IndexOf($argsFromList, '--frames')
    $frames = if ($framesIndex -ge 0) { [int]$argsFromList[$framesIndex + 1] } else { 1110 }
    $mapArgs = @('--load-state', $state, '--press-file', $mapPress, '--press', '6250:down+1:900')
    foreach ($i in 0..21) { $mapArgs += @('--press', "$(6260 + 40 * $i):2:20") }
    return @{ Start = $mapFrame; Frames = $frames; Args = $mapArgs + $argsFromList; Course = $course }
}

function Read-CompletedReplay($Log, $Api, $Case, $Fields) {
    $renderer = Read-ReplayRenderer $Log
    if (!$renderer.StartsWith("efb renderer: $($renderers[$Api]) (", [StringComparison]::Ordinal)) {
        throw "Expected $($renderers[$Api]), got '$renderer'."
    }
    $completed = @((Select-String -LiteralPath $Log -Pattern '^([0-9]+) game frames, headless$').Matches)
    if ($completed.Count -ne 1 -or [long]$completed[0].Groups[1].Value -ne ($Case.Frames + 1)) {
        throw "Expected $($Case.Frames + 1) completed headless fields."
    }
    if ($Case.Course -and !(Select-String -LiteralPath $Log -Pattern "^course: $($Case.Course) \(" -Quiet)) {
        throw "Course $($Case.Course) was not reached."
    }
    $instruction = @((Select-String -LiteralPath $Log -Pattern '^guest: ([0-9]+) instructions ').Matches)
    if ($instruction.Count -ne 1 -or [uint64]$instruction[0].Groups[1].Value -eq 0) {
        throw 'Missing guest instruction count.'
    }
    $ram = Read-ReplayHashes $Log 'RAM'
    foreach ($field in $Fields) {
        if (!$ram.ContainsKey($field)) { throw "Missing RAM checkpoint at field $field." }
    }
    if ($ram.Count -ne $Fields.Count) { throw "Expected $($Fields.Count) RAM checkpoints, got $($ram.Count)." }
    $hashes = @{ RAM = $ram }
    foreach ($stream in @('GX', 'EFB', 'XFB')) { $hashes[$stream] = Read-ReplayHashes $Log $stream $ram }
    if (!($hashes.XFB.Values | Where-Object { $_ -ne 'none' } | Select-Object -First 1)) {
        throw 'No XFB was captured.'
    }
    return @{ Hashes = $hashes; Instructions = $instruction[0].Groups[1].Value }
}

function Compare-Scene($Name, $Fields, $Captures, $Errors) {
    $row = [ordered]@{ Scene = $Name; Result = 'FAIL'; RAM = '-'; GX = '-'; EFB = '-'; XFB = '-'; FirstDifference = '' }
    if ($Errors.Count) {
        $row.FirstDifference = $Errors -join '; '
        return [pscustomobject]$row
    }
    $counts = @{ RAM = 0; GX = 0; EFB = 0; XFB = 0 }
    foreach ($field in $Fields) {
        foreach ($stream in $streams) {
            $vk = $Captures.vulkan.Hashes[$stream][$field]
            $d11 = $Captures.d3d11.Hashes[$stream][$field]
            $d12 = $Captures.d3d12.Hashes[$stream][$field]
            if ($vk -ceq $d11 -and $vk -ceq $d12) { $counts[$stream]++ }
            elseif (!$row.FirstDifference) { $row.FirstDifference = "$stream at $field (VK $vk, D3D11 $d11, D3D12 $d12)" }
        }
    }
    foreach ($stream in $streams) { $row[$stream] = "$($counts[$stream])/$($Fields.Count)" }
    $instructions = @($Captures.Values | ForEach-Object { $_.Instructions } | Sort-Object -Unique)
    if (!$row.FirstDifference -and $instructions.Count -ne 1) {
        $row.FirstDifference = 'Guest instruction counts differ.'
    }
    if (!$row.FirstDifference) { $row.Result = 'PASS' }
    return [pscustomobject]$row
}

Copy-Seed $Seed $seedCopy
Write-Host "GPU parity logs: $run"
$environment = @('NSMBW_RUST_MEMCPY', 'NSMBW_RUST_BODIES', 'NSMBW_RUST_BODIES_VALIDATE', 'NSMBW_RUST_BODIES_SET', 'NSMBW_UBERSHADER')
$previous = @{}
try {
    foreach ($key in $environment) {
        $previous[$key] = [Environment]::GetEnvironmentVariable($key)
        [Environment]::SetEnvironmentVariable($key, $null)
    }
    $env:NSMBW_RUST_MEMCPY = '1'
    if (@($names | Where-Object { $_ -ne 'world-1-1' }).Count) {
        Invoke-Replay (Join-Path $run 'bootstrap') ($baseArgs + @('--press-file', $mapPress, '--save-state', "${mapFrame}:$state", '--frames', "$($mapFrame + 1)"))
        if (!(Test-Path -LiteralPath $state -PathType Leaf)) { throw 'Missing common map checkpoint.' }
    }
    $rows = foreach ($name in $names) {
        $case = Read-Scene $name
        $first = $case.Start + ($hashEvery - $case.Start % $hashEvery) % $hashEvery
        $fields = @(for ([long]$field = $first; $field -le ($case.Start + $case.Frames); $field += $hashEvery) { $field })
        $captures = @{}
        $errors = @(foreach ($api in $renderers.Keys) {
            $dir = Join-Path (Join-Path $run $name) $api
            $argv = $baseArgs + $case.Args + @('--frames', "$($case.Frames)", '--renderer', $api, '--hash-every', "$hashEvery", '--hash-gx', '--hash-efb')
            try {
                Invoke-Replay $dir $argv
                $captures[$api] = Read-CompletedReplay (Join-Path $dir 'replay.log') $api $case $fields
            } catch { "${api}: $($_.Exception.Message)" }
        })
        Compare-Scene $name $fields $captures $errors
    }
} finally {
    foreach ($key in $previous.Keys) { [Environment]::SetEnvironmentVariable($key, $previous[$key]) }
}
$rows | Format-Table -AutoSize -Wrap
if ($rows.Result -contains 'FAIL') { exit 1 }
