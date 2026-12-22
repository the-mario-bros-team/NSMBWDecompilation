$content = Get-Content 'NSMBWDecompilation/src/game/bases.rs'
$newContent = $content[0..302490]
[System.IO.File]::WriteAllLines('NSMBWDecompilation/src/game/bases.rs', $newContent)
Write-Host "Done truncating"
