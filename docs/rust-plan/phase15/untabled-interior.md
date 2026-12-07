# Untabled pointer-table targets that are not function starts

The addresses below appear in `docs/UNTABLED_POINTER_TABLES.md` but are **not**
function starts: their first word is in the middle of a live instruction stream
(not a `stwu`/`mflr`/`blr` prologue) and the preceding word is not a terminator
or branch. They are interior labels, table header words or data words, so they
need no body of their own; the enclosing function carries the translation.

Check rule: read the 32-bit word at the address and the one before it in
`main.dol`; a start requires a prologue word (`9421xxxx`, `7c0802a6`,
`4e800020`) or a preceding `b`/`bc`/`blr`/`nop`/zero.

```
8014B314
8014B318
8014B380
801B89A0
80006648
8000664C
802556E0
801E60C8
801E6608
801E6C68
801E7068
801E7398
8008C888
802EE834
801F9E34
8007CB68
80116358
802ED9D8
```
