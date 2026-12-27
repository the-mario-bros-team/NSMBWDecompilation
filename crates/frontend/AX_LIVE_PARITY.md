# AX live parity beyond World 1-1

Round 13 used the gated `bin-v19` frontend on `tri-beast`, the local SMNE01
revision 1 extraction, and the sweep's World 1 map checkpoint at field 6090.
The reference and both candidate profiles used the PPC interpreter with Rust
body and memcpy hooks disabled. Each run used a fresh copy of the same save
seed, checkpoint, disc and input script.

Each run entered the requested course and completed 1,301 headless fields.
Both candidate WAVs matched the interpreter reference byte for byte, including
the RIFF header. Each capture contained 694,560 stereo PCM frames at 32 kHz,
including nonzero samples. The 13 RAM and 13 GX hashes per run also matched.

| Course | PCM16 blocks | ADPCM blocks | PCM8 blocks | Direct SRC2 blocks | Fixed SRC1 blocks | Cubic SRC blocks | WAV |
|---|---:|---:|---:|---:|---:|---:|---|
| 1-2 | 0 | 0 | 0 | 0 | 0 | 45,053 | Identical |
| 3-1 | 0 | 0 | 0 | 0 | 0 | 38,068 | Identical |
| 8-4, area 1, entrance 0 | 0 | 0 | 0 | 0 | 0 | 41,247 | Identical |

Cubic SRC ran in all three courses. Both candidates matched the reference in
each course. Round 14 checked the remaining routes using the retail archives
and the HOME menu.

SHA-256 of the complete WAV for each course

- 1-2 — `345147e40a8eaecb27f4d7c528ff84afa6d26189a38813d9fdafb21ea835cd29`
- 3-1 — `457f858b52878b5fea57445c5cb3bbab7fcb59b1585b1e45905302c1859eb66e`
- 8-4, area 1, entrance 0 — `5e9bcee5b025dbf10f7b057f534ff0bc373b78938ab7f8a6ad93f86f6693a695`

## Reproduce

Start from a map checkpoint taken at field 6090 with `scripts/to-map.press`.
Run from a separate working directory with a fresh `saves` copy for each
capture. Use the same frontend executable for the reference and candidates.
Set `NSMBW_RUST_BODIES=off` and `NSMBW_RUST_MEMCPY=0` in the process environment.

- Pass `--game <extraction> --interpreter --headless --unpaced --no-audio`,
  `--load-state <checkpoint> --press-file <repo>/scripts/to-map.press` and
  `--frames 1300 --watch-player --hash-every 100 --hash-gx --wav <capture>`.
- Pass `--course 1-2`, `--course 3-1` or `--course 8-4:1:0`. Use the sweep
  inputs `--press 6250:down+1:900` and `--press <field>:2:20` at fields
  6260 through 7100 in steps of 40.
- Leave all AX switches off for the reference. Enable `--native-ax-pcm16`,
  `--native-ax-adpcm` and `--native-ax-pcm8` for the format candidate.
  Enable `--native-ax-direct-src2`, `--native-ax-fixed-src1` and
  `--native-ax-cubic-src` for the SRC candidate. Separate candidates allow the
  sample-format and SRC implementations to handle the same eligible voices.
- Verify the course-entry line, compare RAM and GX hash lines, compare the
  complete WAV files byte for byte, and read each candidate's `native AX`
  block counts. Treat zero blocks as a coverage gap.

On `plexpc`, `cargo test --locked --offline -j 4 -p hw --lib ax::tests` passed
55 tests with zero failures. The authored forward-jump and one-shot fixtures
exercise the PCM16, ADPCM, PCM8, direct SRC2 and fixed SRC1 routes through AI
DMA and check the output samples.

## Round 14 retail route audit

The SMNE01 revision 1 `wii_mj2d_sound.brsar` has 1,884 sequence sounds,
88 stream sounds and six wave sounds. The 35 distinct embedded wave archives
contain 1,682 DSP ADPCM and three PCM16 waves, with zero PCM8. All 88 BRSTM
files in the extraction use DSP ADPCM, including three files outside the
85 distinct stream paths referenced by the BRSAR. Counts use container and
wave metadata.

The two main DOL callers of NW4R `Voice::Setup` call it from the channel and
stream paths. The only direct call to `AxVoice::SetSrcType` at `0x80262DB0`
comes from that setup at `0x802812B8` with mode 5. Mode 5 resolves to 2, 3 or
4. Each writes hardware `SRC_TYPE=0` in `SetVoiceSrcType` at `0x80264680`
and selects a coefficient bank. Modes 0 and 1 would write SRC2 and SRC1,
respectively. The only direct caller of the lower-level setter passes the
resolved mode. The main DOL had no literal pointer to either setter and the
four disc RELs had no relocation to either entry. The embedded PCM16 waves
and ADPCM streams therefore use SRC0 through NW4R, which takes the port's
cubic path in these captures.

`HomeButton2/HomeButtonSe.arc` is a separate route. HBM's sample dispatcher at
`0x80193E00` handles ADPCM, PCM16 and PCM8, and its SRC setup at
`0x801938C0` writes `SRC_TYPE=1` for the synthesized voices. The retail
wavetable has 16 ADPCM samples, one PCM16 sample and zero PCM8 samples.
Following each MIDI note-on through its program and region maps 21 cues
to ADPCM and only `16_start_connect_window.mid` to PCM16. Opening HOME
plays the ADPCM cue `00_home_button.mid`. `SpeakerSe.arc` sounds travel to
the controller speaker and are outside the main stereo WAV.

PCM8 has neither a sample in the audited sound banks nor a BRSTM in the
extraction. Direct SRC2 has no selector in the audited NW4R or HBM playback
paths. Those are bounded retail results for this disc revision.

## Round 14 HOME captures

The stock replay opened and closed HOME from the World 1 map on
`tri-beast` using gated `bin-v19`. The PCM16 replay used the Round 12
frontend build on `plexpc`. For that replay, a disposable copy of the map
checkpoint changed the HOME-opening cue arguments at `0x80176F80` and
`0x80176F94` from 0 to 16, covering the callback and fallback alike. The
patch verified the original words against the retail DOL and changed two
bytes. The Wii Remote implementation reports no IR points, so this test
exercises the retail connect-window sound inside the live HOME scene while
leaving normal Change Order navigation unverified.

| Replay | PCM16 blocks | ADPCM blocks | PCM8 blocks | Direct SRC2 blocks | Fixed SRC1 blocks | WAV |
|---|---:|---:|---:|---:|---:|---|
| Open and close HOME | 0 | 1,706 | 0 | 0 | 1,706 | Identical |
| Open HOME with cue 16 and close | 850 | 430 | 0 | 0 | 1,280 | Identical |

For each case, both candidate WAVs matched their own interpreter reference
byte for byte, including the RIFF header and 299,424 stereo PCM frames.
All 12 RAM and GX hashes matched within each case. The complete WAV SHA-256
values were `02288c9169e2371387f2a25f9e6125a5a1d559ab3d08b69d1b8ed70ffde39a6b`
for stock HOME and `f26edec844be3dbeacc6631451a29824936a3e5d115daadedd2890301a970a8d`
for the cue 16 replay.

Reuse the replay setup above with the map checkpoint at field 6090,
`--press-file <repo>/scripts/scenes/map-home.press` and `--frames 560`.
Skip the course override and extra presses. Use the same executable and
checkpoint for the reference and each candidate in a case. The format
candidate enables the PCM16, ADPCM and PCM8 switches. The SRC candidate
enables direct SRC2 and fixed SRC1. Compare each complete WAV and its
RAM and GX hash lines to its case's reference.

## Round 15 HOME navigation with emulated IR

For local play, `--ir-pointer` enables mouse and right-stick aiming. Use
the configured Wii A button to select. Coordinates are normalized to the
game picture and calibrated for the default below-screen sensor bar.
The emulated remote reports two lights when the game enables its IR camera.
Physical aiming is off by default.

The World 1 map replay used the original field 6090 checkpoint on `plexpc`.
It opened HOME with the existing `map-home.press` input, selected Wii Remote
Settings and then selected Change Order. The game ran the original
`16_start_connect_window.mid` cue and produced 850 native PCM16 blocks and
2,946 native ADPCM blocks over 561 fields. KPAD reported a valid pointer at
both selections. The checkpoint and retail executable were left intact.

With and without the native format switches, the full WAV files matched
byte for byte, with 299,424 stereo PCM frames each. The 12 RAM and GX
checkpoint hashes also matched. The complete WAV SHA-256 was
`103284688eb9a76694b2061d757e50b0259f92a36f2b490abd3021e0866fd46a`.

For the default-off check, the pre-change and updated frontends ran the
stock `map-home.press` for 211 fields from the same checkpoint. All six
RAM and GX hashes matched, and the complete WAV files were identical
with 112,608 stereo PCM frames each.

Use the Round 14 replay options and add the following presses to
`map-home.press`.

```text
6240:ir=0.5,0.86:100 6280:a:10
6350:ir=0.66,0.60:100 6400:a:10
```

The coordinates run from the picture's top left to its bottom right.
`ir=off` hides the pointer for the specified fields. Scripted IR is explicit
and does not require `--ir-pointer`. For the native format candidate, enable
`--native-ax-pcm16` and `--native-ax-adpcm`.
