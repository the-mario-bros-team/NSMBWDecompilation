cd NSMBWDecompilation
cargo check
node tools/doc-lint.mjs src
node tools/check-source-integrity.mjs
node tools/merge-ledger.mjs | Out-Null
node tools/verify-ledger.mjs --enforce-bodies
Write-Host 'verify-ledger exit:' $LASTEXITCODE
