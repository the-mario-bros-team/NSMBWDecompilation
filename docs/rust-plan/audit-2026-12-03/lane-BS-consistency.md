# Lane BS — published evidence vs. code consistency check (2026-12-03 second audit wave)

Method: extracted each FIXED body from `src/**/*.rs` by its `fn_<addr>`/`FUN_<addr>` anchor and
compared the claimed constant/offset/mask/argument/order with the Rust text. Two addresses have
no `fn_<addr>` name (`0x8015F480` -> `game::task::step_float_clamped`, `0x8023C610` ->
`bres::mdl_buffer_word_emit`) and were located by their `Ghidra:` doc lines. Named helpers
(`sincos_table`, `band_table_sincos`, `fn_80296260`, `fn_802963b0`, `ramp_80260000`, `ramp_102`,
`scroll_progress`) were checked directly. Disassembled only where a wording/code difference could
hide a polarity or rounding error: `0x8001CBF0`, `0x80772AD0`, `0x802BBFD0`, `0x8028E5E0`,
`0x80269E10`. No source files were edited.

Totals: **180 FIXED bodies/claims checked — 180 MATCH, 0 MISMATCH, 0 NOT-FOUND.**

Per-lane MATCH counts: A 5, B 5, C 5, E 10, F 8, K 5, L 2, G 11, I 6, J 4, N 3, O 3, P 2,
Q 7, S 4, U 3, V 7, R 2, W 4, X 2, AA 5, AB 7, AC 7, AE 1, Z 8, AD 4, AG 2, AF 4, AI 3,
AJ 6, AK 2, AL 1, AN 6, AP 1, AH 13, AM 10, BH 2, BC 3.

## Spot-checked with the shipped listing
- `0x8001CBF0`: `0x8001CC04 lwz r4,0xFFFFA6C0(r13)` = SDA-0x5940; `0x8001CC44 addi r4,r4,0x2670`
  = 0x80352670; slots +0x18/+0x1C both `bcctr` with r3/r4 live -> code `G_SDA_5940` + two
  `call2(.., W271_WIPE_RECORD_CIRCLE=0x80352670)`. MATCH.
- `0x80772AD0`: `0x80772B88 rlwinm r0,r31,1,31,31; 0x80772B8C add; 0x80772B90 srawi r3,r0,1`
  (= floor). Code `((span as i32) >> 1)` is the same floor; MATCH.
- `0x802BBFD0`: `0x802BC084/8C/9C/A4/BC/C4/DC/E4/F4/FC` load indices 1/6/4/9/0/5/3/8/2/7 for the
  documented `third_is_zero` ternary; code ladder matches exactly. MATCH.
- `0x8028E5E0`: `0x8028E664 bc 4,1`/`0x8028E670 bc 4,0` return 3 only on ordered GT/LT; `0x8028E6CC
  bc 4,1` returns 1 unless GT. Code `b > 0.0`/`b < 0.0`/`!(sum > 1.0)`. MATCH (NaN falls through).
- `0x80269E10`: `0x80269E28 cmp` signed; code `read_i32` compare. MATCH.

## Non-blocking wording notes (code agrees with the listing, not the report prose)
- Lane B `0x80772AD0`: report says "changed to `(span as i32 / 2)`"; code actually uses `>> 1`,
  which is the listing's `srawi` floor (the report prose would truncate toward zero).
- Lane AC `0x8017A120/8017AF70/8017BA40`: `0x8017CF10` helper's parameter *names* are
  `(button_table, menu)` but its body reads count from arg1+0xC and name from arg2+0xB4; every
  caller passes `(menu, button_table)` as the evidence says. Behaviour matches.
- Lane Q `0x8000E910`: parameter names `scale`/`offset` are swapped relative to their roles
  (r5 translation applied last, r6 scale factors); the arithmetic/order matches the claim.

## Verified clean re: the review-correction entries
`0x807986B0/0x807987E0` (read_u16 as i16 at 0x8031D454, +0x2B4), `0x80780E20` (level==0 -> 1.0,
else 0.95), `0x801938C0` (mask 0xFFFD_FFFF), `0x80189E70` (`<<15`, no `&0x1FFFF`), `0x80798F10`
(returns `index`, remap to 2/4), `0x8075DC40` (record+0x04/0x0C/0x10, arms reversed),
`0x80296820` (f2 = 2*(pi*r1), f1 = 0x80*r2), `0x802BBFD0` (third?1:6 / 4:9 / 0:5 / 3:8 / 2:7),
`0x802BBF40` (`wrapping_sub(1) < 2` = modes 1/2 FAST), `0x80C509B0` (store on `length <= limit`).
