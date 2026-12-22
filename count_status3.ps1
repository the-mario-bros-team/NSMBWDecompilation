$rows = Get-Content 'NSMBWDecompilation/ledger/functions.csv' | Select-Object -Skip 1
$counts = @{}
foreach ($row in $rows) {
  $parts = $row -split ',', 7
  if ($parts.Length -ge 4) {
    $s = $parts[3].Trim()
    $counts[$s] = ($counts[$s] + 1)
  }
}
$counts.GetEnumerator() | Sort-Object Name | ForEach-Object { Write-Output "$($_.Key) = $($_.Value)" }
Write-Output "TOTAL = $($rows.Count)"
