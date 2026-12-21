# Read and validate the frontend's replay checkpoints and finalized PCM captures.

function Get-ReplayDigest($Value) {
    $json = ConvertTo-Json -InputObject $Value -Compress -Depth 12
    return Get-ReplayBytesDigest ([Text.Encoding]::UTF8.GetBytes($json))
}

function Get-ReplayBytesDigest([byte[]]$Bytes) {
    $hash = [Security.Cryptography.SHA256]::Create()
    try {
        return [BitConverter]::ToString($hash.ComputeHash($Bytes)).Replace('-', '').ToLowerInvariant()
    } finally {
        $hash.Dispose()
    }
}

function Read-ReplayProof($Path, [bool]$Required = $false) {
    $proof = @{}
    foreach ($line in (Get-Content -LiteralPath $Path)) {
        if ($line -cnotmatch '^replay (inputs|setup) v1:') { continue }
        if ($line -cnotmatch '^replay (inputs|setup) v1: ([0-9a-f]{64})$') {
            throw "Malformed replay input proof in '$Path'."
        }
        $kind = $Matches[1]
        if ($proof.ContainsKey($kind)) { throw "Duplicate replay $kind proof in '$Path'." }
        $proof[$kind] = $Matches[2]
    }
    if ($proof.Count -eq 0 -and -not $Required) { return $null }
    if ($proof.Count -ne 2) { throw "Missing replay input proof in '$Path'." }
    return $proof
}

function Read-ReplayPcmReceipt($Path, [bool]$Required = $false) {
    $receipt = $null
    foreach ($line in Get-Content -LiteralPath $Path -ErrorAction Stop) {
        if ($line -cnotmatch '^replay pcm v1:') { continue }
        if ($null -ne $receipt) { throw "Duplicate PCM receipt in '$Path'." }
        $frames = [uint64]0
        if ($line -cnotmatch '^replay pcm v1: frames=([1-9][0-9]*) sha256=([0-9a-f]{64})$' -or
            -not [uint64]::TryParse($Matches[1], [ref]$frames)) {
            throw "Malformed PCM receipt in '$Path'."
        }
        $receipt = @{ Frames = $frames; Digest = $Matches[2] }
    }
    if ($null -eq $receipt -and $Required) {
        throw "Missing PCM receipt in '$Path'. Regenerate the capture for strict verification."
    }
    return $receipt
}

function Assert-ReplayPcmReceipt($Path, $Pcm, [bool]$Required = $false) {
    $receipt = Read-ReplayPcmReceipt $Path $Required
    if ($null -ne $receipt -and ($receipt.Frames -ne $Pcm.Frames -or $receipt.Digest -cne $Pcm.Digest)) {
        throw "PCM receipt mismatch in '$Path'. Expected $($receipt.Frames) stereo frames ($($receipt.Digest)), got $($Pcm.Frames) ($($Pcm.Digest))."
    }
}

function Read-ReplayTitleSaveReceipt($Path, [bool]$Required = $false) {
    $receipt = $null
    foreach ($line in Get-Content -LiteralPath $Path -ErrorAction Stop) {
        if ($line -cnotmatch '^replay title save v1:') { continue }
        if ($null -ne $receipt) { throw "Duplicate title save receipt in '$Path'." }
        if ($line -cnotmatch '^replay title save v1: initial=([0-9a-f]{64}) final=([0-9a-f]{64})$') {
            throw "Malformed title save receipt in '$Path'."
        }
        $receipt = @{ Initial = $Matches[1]; Final = $Matches[2] }
    }
    if ($null -eq $receipt -and $Required) {
        throw "Missing title save receipt in '$Path'. Capture both sweeps with -CaptureTitleSaveParity."
    }
    return $receipt
}

function Read-E1StreamBindingInput($Lines, $Source) {
    $reports = @($Lines | Where-Object { $_ -match '^\s*E1 stream binding input\b' })
    if ($reports.Count -ne 1 -or $reports[0] -cnotmatch
        '^E1 stream binding input v1: sha256=([0-9a-f]{64}) calls=([12]) bytes=([1-9][0-9]{0,4})$') {
        throw "Expected one E1 stream binding input report in '$Source'."
    }
    $inputProof = @{ Digest = $Matches[1]; Calls = [int]$Matches[2]; Bytes = [int]$Matches[3] }
    if ($inputProof.Bytes -gt 0x4000 -or $inputProof.Bytes % $inputProof.Calls -ne 0) {
        throw "Invalid E1 stream binding byte count in '$Source'."
    }
    return $inputProof
}

function Assert-E1StreamCapture($Path, $Expected) {
    $lines = @(Get-Content -LiteralPath $Path -ErrorAction Stop |
        Where-Object { $_ -match '^\s*E1 stream binding\b' })
    if (-not $Expected) {
        if ($lines.Count) { throw "Unexpected E1 stream binding in '$Path'." }
        return
    }
    $loaded = Read-E1StreamBindingInput $lines $Path
    if ($loaded.Digest -cne $Expected.Digest -or $loaded.Calls -ne $Expected.Calls -or
        $loaded.Bytes -ne $Expected.Bytes) {
        throw "E1 stream binding identity mismatch in '$Path'."
    }
    if ($lines -match '^\s*E1 stream binding:\s*declined\b') {
        throw "E1 stream binding declined in '$Path'."
    }
    $finish = @($lines | Where-Object {
        $_ -match '^\s*E1 stream binding:' -and $_ -cnotmatch '^E1 stream binding: queued at field [0-9]+$'
    })
    if ($finish.Count -ne 1 -or $finish[0] -cnotmatch '^E1 stream binding: calls=([0-9]+) bytes=([0-9]+)$') {
        throw "Expected one E1 stream binding completion report in '$Path'."
    }
    $calls = $Matches[1]
    $bytes = $Matches[2]
    if ($calls -cne [string]$Expected.Calls -or $bytes -cne [string]$Expected.Bytes) {
        throw "E1 stream binding expected $($Expected.Calls) calls and $($Expected.Bytes) bytes, got $calls calls and $bytes bytes in '$Path'."
    }
}

function Read-NativeAxBlocks($Path, [ValidateSet('PCM16', 'ADPCM', 'PCM8', 'cubic SRC', 'polyphase SRC', 'remote SRC')][string]$Route = 'PCM16', [bool]$Required = $true) {
    $name = "native AX $Route"
    $reports = @(Select-String -LiteralPath $Path -Pattern ('^\s*' + $name + '\b'))
    if (-not $Required -and $reports.Count -eq 0) { return [uint64]0 }
    $blocks = [uint64]0
    if ($reports.Count -ne 1 -or $reports[0].Line -cnotmatch ('^' + $name + ': blocks=([0-9]+)$') -or
        -not [uint64]::TryParse($Matches[1], [ref]$blocks)) {
        throw "Expected one $name block count in '$Path'."
    }
    return $blocks
}

function Read-ReplayHashes($Path, $Stream, $RamHashes) {
    $prefix = switch ($Stream) {
        'RAM' { 'hash at field' }
        'GX' { 'gx hash at field' }
        'EFB' { 'efb hash after field' }
        'XFB' { 'xfb hash after field' }
    }
    $digest = if ($Stream -eq 'XFB') { '[0-9a-f]{16}|none' } else { '[0-9a-f]{16}' }
    $hashes = @{}
    foreach ($line in Get-Content -LiteralPath $Path -ErrorAction Stop) {
        if (-not $line.StartsWith($prefix)) { continue }
        $field = 0L
        if ($line -notmatch "^$prefix ([0-9]+): ($digest)$" -or
            -not [long]::TryParse($Matches[1], [ref]$field)) {
            throw "Malformed $Stream checkpoint in '$Path': $line"
        }
        if ($hashes.ContainsKey($field)) { throw "Duplicate $Stream checkpoint at field $field in '$Path'." }
        $hashes[$field] = $Matches[2]
    }
    if ($null -ne $RamHashes) {
        foreach ($field in ($RamHashes.Keys | Sort-Object)) {
            if (-not $hashes.ContainsKey($field)) { throw "$Stream checkpoint at field $field is missing in '$Path'." }
        }
        foreach ($field in ($hashes.Keys | Sort-Object)) {
            if (-not $RamHashes.ContainsKey($field)) { throw "$Stream checkpoint at field $field is unexpected in '$Path'." }
        }
    }
    if ($hashes.Count -eq 0) { throw "No $Stream checkpoints in '$Path'." }
    return $hashes
}

function Read-ReplayRenderer($Path) {
    $lines = @(Select-String -LiteralPath $Path -CaseSensitive -Pattern '^efb renderer:' -ErrorAction Stop)
    if ($lines.Count -eq 0) { throw "Missing EFB renderer in '$Path'." }
    if ($lines.Count -ne 1 -or $lines[0].Line -cnotmatch '^efb renderer: .+ \(.+\) at 1x$') {
        throw "Invalid EFB renderer in '$Path'."
    }
    return $lines[0].Line
}

function Read-ReplayPcm($Path) {
    # The frontend writes a fixed 44-byte header immediately followed by PCM.
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead((Resolve-Path -LiteralPath $Path -ErrorAction Stop).Path))
    try {
        $stream = $reader.BaseStream
        if ($stream.Length -lt 44) { throw "Incomplete WAV capture '$Path'." }
        $riff = [Text.Encoding]::ASCII.GetString($reader.ReadBytes(4))
        $riffBytes = $reader.ReadUInt32()
        $format = [Text.Encoding]::ASCII.GetString($reader.ReadBytes(8))
        $formatBytes = $reader.ReadUInt32()
        $codec = $reader.ReadUInt16()
        $channels = $reader.ReadUInt16()
        $rate = $reader.ReadUInt32()
        $bytesPerSecond = $reader.ReadUInt32()
        $frameBytes = $reader.ReadUInt16()
        $bits = $reader.ReadUInt16()
        $data = [Text.Encoding]::ASCII.GetString($reader.ReadBytes(4))
        $pcmBytes = $reader.ReadUInt32()
        if ($riff -cne 'RIFF' -or $format -cne 'WAVEfmt ' -or $formatBytes -ne 16 -or $codec -ne 1 -or
            $channels -ne 2 -or $rate -ne 32000 -or $bytesPerSecond -ne 128000 -or
            $frameBytes -ne 4 -or $bits -ne 16 -or $data -cne 'data') {
            throw "Expected a frontend 32 kHz stereo 16-bit PCM WAV capture in '$Path'."
        }
        if ($riffBytes -ne ($stream.Length - 8) -or $pcmBytes -ne ($stream.Length - 44) -or $pcmBytes % 4 -ne 0) {
            throw "Incomplete WAV data in '$Path'."
        }
        if ($pcmBytes -eq 0) { throw "Empty PCM capture in '$Path'." }
        $sha256 = [Security.Cryptography.SHA256]::Create()
        try {
            $digest = [BitConverter]::ToString($sha256.ComputeHash($stream)).Replace('-', '').ToLowerInvariant()
        } finally {
            $sha256.Dispose()
        }
        return @{ Frames = [uint64]($pcmBytes / 4); Digest = $digest }
    } finally {
        $reader.Dispose()
    }
}
