$csv = Import-Csv 'NSMBWDecompilation/ledger/functions.csv'
$csv | Group-Object status | ForEach-Object { Write-Output ($_.Name + ': ' + $_.Count) }
Write-Output ('Total: ' + $csv.Count)