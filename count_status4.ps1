$content = Get-Content 'NSMBWDecompilation/ledger/functions.csv' -Raw
$lines = $content -split "\n"
$counts = @{}
foreach ($line in $lines) {
  if ($line -match '^([^,]+),([^,]+),([^,]+),([^,]+),') {
    $s = $matches[4].Trim()
    $counts[$s] = ($counts[$s] + 1)
  }
}
$counts.GetEnumerator() | Sort-Object Name | ForEach-Object { Write-Output "$($_.Key) = $($_.Value)" }
Write-Output "TOTAL = $($lines.Length)"
