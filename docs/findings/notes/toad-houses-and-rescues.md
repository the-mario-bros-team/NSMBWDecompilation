# Toad Houses and Toad rescues

Addresses are US `main.dol`, or P1 for `d_basesNP` (subtract `0x16D680` for the address in NSMBWDecompilation).
Sources: our own disassembly and the game's stage and map files. Parts were cross-checked with NSMBW-Decomp.

## The three houses

| House | Stage | Game | Prize |
|---|---|---|---|
| Green | 0W-26 | Shoot balloons | 1 to 4 lives per balloon: `((param >> 12) & 3) + 1` |
| Red | 0W-27 (second house in W1 and W3: 0W-29) | 18 cards: 7 pairs of items, 2 Bowser, 2 Bowser Jr. | One item per pair |
| Yellow | 0W-28 (also 04-29, 07-29) | One chest | Star (chest parameter 7) |

Red house: the manager's `create` (P1 `0x8086A470`) picks one of 6 fixed layouts with `rndInt(6)`. A card's item is
`(param >> (8 + 4 * layout)) & 0xF` (`getPanelItem`, P1 `0x80869920`).

## When a house appears

- `checkZoromeTime` (`0x8005C830`) runs at the goal with 2 or more players. Last two timer digits equal and not 00:
  11 and 22 = green, 33 to 88 = red, 99 = yellow.
- One player with the rescue Toad: the last digit decides. 0 to 2 = green, 3 to 8 = red, 9 = yellow.
- The house is put on the world's start node by `procCourseClear` (`0x800FB9E0`).
- Used houses open again after a Game Over and after the first clear of 8-Castle
  (`procRestoreAllKinokoHouse`, `0x800FBDA0`).

`dInfo_c`: +0x64 = the matching digit, +0x68 = rescue flag.

## Rescue courses

`dInfo_c` has one byte per world: +0x395 = the rescue course now, +0x39F = the one before, +0x3A9 = invalid flag.
The value 42 means "no course".

`SelectKinopioGameCourse` (`0x800FCCA0`):

```
if (course[world] != 42) return 0;
do   pick = GetKinopioGameAllowedCourse(world, rndInt(count));
while (count > 1 && (pick == previous[world] || pick == course just played (+0x54)));
if (pick == course just played)  course = previous = 42;
else                             previous = course, course = pick;
invalid[world] = 0;  ClearKinopioChukan();  return picked;
```

`InitKinopioCourse` (US `0x800FCA00`) starts with course 1-1 in World 1.

## The "Help!" balloon on the map: `daWmKinoBalloon_c`

A 3D actor (profile 0x2A7, size 0x208, class init P1 `0x808D78C0`), not a layout pane. Model `cobKinopio`.

| Field | Meaning |
|---|---|
| +0x124 | Visible |
| +0x184 | Map node; below 0 = hidden |
| +0x1A8 | Model |
| +0x1F0 | State: 0 idle, 1 grow, 2 shrink |
| +0x1F4, +0x1F8 | Scale step (target / 10) and target |
| +0x1FC | Handle of the sweat effect `Wm_cs_kinopiosweat` |

Type = `(param >> 16) & 0xFF`: 0 = visible, 1 = hidden until it appears, 2 = old balloon to be removed, 3 = hidden.

`daWmMap_c::createMapActors` (P1 `0x808E1750`) creates it on the rescue course.

## The Toad in the block (d_enemiesNP)

Addresses are P1; add `0x5D360` for the address in NSMBWDecompilation.

- Classes `daEnBlockHatenaPlayer_c` (class init `0x809C2DD0`) and `daEnBlockRengaPlayer_c` (`0x809C2E50`).
- Wait state `0x809C3B10`: while +0x6F8 is not 0 the Toad is still inside and cries (`0x809C35A0`, sound 0x43B for
  each near player).
- On the hit, the block calls `createItemKinopio` (`0x8005F4D0`), which makes the Toad a player actor in a free slot.
