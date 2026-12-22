$c = @{}
Import-Csv 'NSMBWDecompilation/ledger/functions.csv' | ForEach-Object {
    $s = $_.status.Trim()
    if ($c.ContainsKey($s)) { $c[$s]++ } else { $c[$s] = 1 }
}
$c.Keys | Sort-Object | ForEach-Object { Write-Output "$_ = $($c[$_])" }
$total = 0
foreach ($v in $c.Values) { $total += $v }
Write-Output "TOTAL = $total"
