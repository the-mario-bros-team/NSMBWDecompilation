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

Cubic SRC ran in all three scenes. Live coverage remains open for the other
five routes. The candidate WAVs had no differing bytes, so this round found
no audio mismatch to fix.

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
