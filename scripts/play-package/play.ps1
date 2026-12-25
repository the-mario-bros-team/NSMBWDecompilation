# Starts the NSMBW Rust port. The first start builds the game program on this
# PC from the source folder (also after the source changes), then asks for your
# own extracted copy of the game. -Check only says what it found.
param([switch]$Check)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$exe = Join-Path $root 'nsmbw-port.exe'
$source = Join-Path $root 'source'
$version = (Get-Content (Join-Path $root 'VERSION') -Raw).Trim()
$builtFile = Join-Path $root 'built.txt'
# A short path: the C parts of the build fail in deeply nested folders.
$target = if ($env:NSMBW_BUILD_DIR) { $env:NSMBW_BUILD_DIR } else { Join-Path $env:LOCALAPPDATA 'NSMBW-Rust\build' }

function Confirm-Install($what, $arguments) {
    Write-Host "`n$what is needed to build the game and isn't installed."
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { throw "Install $what, then start Play.cmd again." }
    if ((Read-Host "Install it now with winget? (y/n)") -ne 'y') { throw "Install $what, then start Play.cmd again." }
    & winget @arguments
}

function Find-Cargo {
    # rustup's own first: it reads the Rust version the source asks for.
    $own = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path $own) { return $own }
    $found = Get-Command cargo.exe -ErrorAction SilentlyContinue
    if ($found) { return $found.Source }
}

function Find-VisualStudio {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { return }
    & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1
}

# The newest Windows SDK that has the C runtime (some are installed without it).
function Find-Sdk {
    $include = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Include'
    Get-ChildItem $include -Directory -ErrorAction SilentlyContinue | Where-Object { Test-Path (Join-Path $_.FullName 'ucrt\stdio.h') } |
        Sort-Object { [version]$_.Name } | Select-Object -Last 1 -ExpandProperty Name
}

# The game folder: the one in port.toml, else asked for once.
function Get-Game {
    $toml = Join-Path $root 'port.toml'
    $game = $null
    if (Test-Path $toml) {
        $m = Select-String -Path $toml -Pattern "^\s*game_dir\s*=\s*['""](.+)['""]" | Select-Object -First 1
        if ($m) { $game = $m.Matches[0].Groups[1].Value }
    }
    if (-not $game -or -not (Test-Path (Join-Path $game 'sys\boot.bin'))) {
        Add-Type -AssemblyName System.Windows.Forms
        $pick = New-Object System.Windows.Forms.FolderBrowserDialog
        $pick.Description = 'Pick your extracted copy of New Super Mario Bros. Wii (the folder with "sys" and "files" in it).'
        if ($pick.ShowDialog() -ne 'OK') { throw 'No game folder was picked.' }
        $game = $pick.SelectedPath
        if (-not (Test-Path (Join-Path $game 'sys\boot.bin'))) { throw "$game has no sys\boot.bin: it isn't an extracted copy of the game." }
        Set-Content $toml "game_dir = '$game'" -Encoding ascii
    }
    $game
}

# Whether it is the disc the Rust rewrite is written for: USA, revision 1.
function Test-Usa($game) {
    $disc = [IO.File]::ReadAllBytes((Join-Path $game 'sys\boot.bin'))[0..7]
    [Text.Encoding]::ASCII.GetString($disc[0..5]) -eq 'SMNE01' -and $disc[7] -eq 1
}

function Build-Game {
    $cargo = Find-Cargo
    if (-not $cargo) {
        Confirm-Install 'Rust' @('install', '--id', 'Rustlang.Rustup', '-e')
        $cargo = Find-Cargo
    }
    $vs = Find-VisualStudio
    if (-not $vs -or -not (Find-Sdk)) {
        Confirm-Install 'The Visual Studio C++ build tools' @('install', '--id', 'Microsoft.VisualStudio.2022.BuildTools', '-e', '--override',
            '--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended')
        $vs = Find-VisualStudio
    }
    if (-not $cargo -or -not $vs) { throw 'The build tools are still missing. Start Play.cmd again after installing them.' }
    $sdk = Find-Sdk
    $cmake = Join-Path $vs 'Common7\IDE\CommonExtensions\Microsoft\CMake'
    $ninja = Join-Path $cmake 'Ninja'
    if (-not (Get-Command cmake -ErrorAction SilentlyContinue) -and -not (Test-Path (Join-Path $cmake 'CMake\bin\cmake.exe'))) {
        Confirm-Install 'CMake' @('install', '--id', 'Kitware.CMake', '-e')
    }
    if ($Check) { Write-Host "cargo: $cargo`nVisual Studio: $vs`nWindows SDK: $sdk`nbuild folder: $target"; return }

    # System32 first: some Python installs put a reg.py ahead of reg.exe, which breaks vcvars.
    $vcvars = Join-Path $vs 'VC\Auxiliary\Build\vcvars64.bat'
    $vars = cmd /c "set `"PATH=$env:SystemRoot\System32;%PATH%`" && call `"$vcvars`" $sdk >nul && set"
    foreach ($line in $vars) { $k, $v = $line -split '=', 2; if ($k -and $null -ne $v) { Set-Item "Env:$k" $v } }
    if (Test-Path (Join-Path $ninja 'ninja.exe')) {
        $env:PATH = "$ninja;$(Join-Path $cmake 'CMake\bin');$env:PATH"
        $env:CMAKE_GENERATOR = 'Ninja'
    } else {
        $env:CMAKE_GENERATOR = 'NMake Makefiles'
    }
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_INCREMENTAL = '0'
    $env:RUSTFLAGS = '-C target-cpu=native'   # made for this PC's own processor

    Write-Host "`nBuilding the game for this PC. This happens once and takes 10 to 40 minutes;"
    Write-Host "it downloads Rust libraries, so it needs the internet.`n"
    Push-Location $source
    try {
        & $cargo build --release -p frontend
        if ($LASTEXITCODE) { throw 'The build failed (see the messages above).' }
    } finally {
        Pop-Location
    }
    Copy-Item (Join-Path $target 'release\nsmbw-port.exe') $exe -Force
    Set-Content $builtFile $version -Encoding ascii
    Write-Host "`nBuilt."
}

$built = if (Test-Path $builtFile) { (Get-Content $builtFile -Raw).Trim() } else { '' }
if ($Check) { Build-Game; "needs building: $(-not (Test-Path $exe) -or $built -ne $version)"; exit 0 }
if (-not (Test-Path $exe) -or $built -ne $version) { Build-Game }
$game = Get-Game

# The list of shaders the game uses, so they are all made before the first picture.
New-Item -ItemType Directory -Force (Join-Path $root 'cache') | Out-Null
$keys = Join-Path $root 'cache\pipelines.keys'
$all = @(Get-Content (Join-Path $root 'data\pipelines.keys')) + @(Get-Content $keys -ErrorAction SilentlyContinue) | Sort-Object -Unique
[IO.File]::WriteAllText($keys, (($all -join "`n") + "`n"))

# The Rust rewrite replaces the game's functions on the USA disc, revision 1;
# its addresses don't fit other discs, which run the original code.
if (Test-Usa $game) {
    $env:NSMBW_RUST_BODIES = 'direct'
} else {
    Write-Host 'This disc is not the USA revision 1 one: the Rust rewrite stays off.'
}
Set-Location $root
# The game's own code is interpreted: speed comes from the Rust rewrite, not
# from translating the original code.
& $exe --interpreter
exit $LASTEXITCODE
