# Function findings from the modding project

[Search the findings](https://the-mario-bros-team.github.io/NSMBWDecompilation/findings/) ·
[Source CSV](functions.csv) ·
[Machine-readable index](https://the-mario-bros-team.github.io/NSMBWDecompilation/findings.json)

The `nsmbw-findings` contributors supplied 376 proposed names and descriptions
from their modding work. They compared the results with
[`3d394b1`](https://github.com/the-mario-bros-team/NSMBWDecompilation/tree/3d394b1).
The CSV preserves that snapshot, including 56 correction reports. Its file
names, line numbers and comments describe that revision, even where the
current Rust source has since changed.

| At the comparison revision | Addresses |
|---|---:|
| Matched by address in the [translation ledger](../../ledger/functions.csv) | 287 |
| Rust declaration outside the ledger | 32 |
| No declaration identified by the contributors | 57 |

The last two groups do not add to the translated count. The findings search
keeps proposed names separate from Rust identifiers and existing symbol
candidates. A name can describe a role even when the original spelling is
unknown. Confidence comes from the contributors (314 high, 58 medium, 4 low).
The four low-confidence entries are leads for further checks.

## Reading the addresses

`address` is a US revision 1 program address or a synthetic REL address.
`p1_address` is the corresponding European revision 1 address. For `main.dol`
use the [E1 address map](../../crates/game-version/address-map.txt), including
the short ranges at version boundaries. For `d_basesNP` subtract `0x16D680`
from P1. For `d_enemiesNP` add `0x5D360`. US revision 2 offsets can differ.

## Corrections verified against the US build

| Site | What the instruction or data establishes |
|---|---|
| `0x800647BC` | `lfs f31,-0x7548(r2)` loads the squared-distance limit `1.0e9` from `0x8042BB38`. |
| `0x800220D0..0x800220DC` | The signed low half of the table address gives `0x802EE2F0`. Its four rescue power-ups are `0, 0, 1, 4`. |
| `0x8019AA40` and `0x8019AAEC` | Each pitch call receives the sound pointer loaded from the returned handle. |
| `0x80197584..0x801975A0` | Actor player IDs above three become the wildcard `-1` before the priority comparison. |
| `0x80275780` → `0x80275FD0` | The sound archive writes through byte `0x1F` of SoundInfo. Callers need eight words. |
| `0x801AB294..0x801AB2B8` | Register `r4` holds `0x801AB990` when the alarm initializer installs the decrementer handler in exception slot eight. |

## Contributor notes

- [Player models, rider state and rescue bubbles](notes/player-yoshi-bubble.md)
- [Toad Houses, timers and rescues](notes/toad-houses-and-rescues.md)
- [Sound priority, pan and voice handles](notes/sound.md)
- [Disc access, memory and OS alarms](notes/disc-memory-os.md)
- [Effect groups and particle storage](notes/effects.md)
- [Boss key states and hand positions](notes/boss-key.md)

These notes are contributor observations. They have not all been replayed.
The contributors credit the address map by Ninji, CLF78 and RoadrunnerWMC.
They report cross-checks against NSMBW-Decomp and mkwcat’s nsmbw-project
headers. The `also_named_in_nsmbw_decomp` field preserves all 44 reported
symbol overlaps. That flag alone does not establish the origin of a name.
