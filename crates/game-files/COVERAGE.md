# Retail parser census

US extraction, 348,240,845 bytes. The baseline is `63bb2991`. Counts describe
the readers in this crate. The rendering and audio crates can interpret more
of the data. A file can contain many resources of several kinds.

## Before and after

| Unit | Total | Before | After |
| --- | ---: | ---: | ---: |
| Files with payloads routed to a reader | 1,177 | 1,177 | 1,177 |
| Empty filenames parsed as build metadata | 7 | 0 | 7 |
| Direct U8 members routed to a reader | 2,933 | 2,933 | 2,933 |
| BRRES or BRTEX files with typed body readers | 519 | 0 | 519 |
| Sections with a format-specific body reader | 6,296 | 0 | 6,296 |

The existing disc check accepted the seven empty markers by prefix. It also
checked resource directories and extents. The new readers extract the numeric
revision, copy dates and times, and the section data below. No payload file
extension lacked a reader at baseline.

## Resource bodies

The 518 BRRES members are in Object (431), WorldMap (53), MovieDemo (31)
and Env (3). HOME adds one standalone BRTEX. File counts overlap by row.

| Section | Files | Sections | What `brres::read` exposes |
| --- | ---: | ---: | --- |
| MDL0 v11 | 500 | 918 | 11,575 attribute arrays, 4,582 shapes and draw commands, 5,636 joints, 2,473 materials and 6,627 samplers |
| TEX0 v3 | 496 | 3,427 | 3,527 tiled mip levels, dimensions, format, LOD range and RGBA decoding |
| CHR0 v5 | 219 | 1,274 | 22,784 bone tracks, 116,317 channel descriptors including 33,371 animated channels |
| SRT0 v5 | 153 | 234 | 531 texture transform tracks, matrix slots and channel descriptors |
| PAT0 v4 | 104 | 301 | 326 pattern tracks, names, fixed texture and palette pairs or timed key records |
| CLR0 v4 | 78 | 121 | 267 color tracks, register masks and RGBA samples |
| VIS0 v4 | 8 | 13 | 96 visibility tracks, constant states or packed frame bits |
| PLT0 v3 | 4 | 5 | Palette format and bounded two-byte entries |
| SCN0 v5 | 3 | 3 | 115 named scene records grouped by kind |

* `Model::draws` retains DrawOpa and DrawXlu order, priority and indices into
  the shape, material and bone dictionaries. `Model::joints` exposes parent
  IDs, local transforms and both bind matrices. `Shape::arrays` selects
  vertex streams. Use `Attribute::vector` for positions, normals and UVs,
  and `Attribute::color` for RGB565, RGBA6 and RGBA8.
* `Model::surfaces` exposes culling, stage counts and sampler bindings.
  `Sampler::rgba` accepts the entries returned by `brres::read` and a mip
  index. It resolves TEX0 and PLT0 names separately for the 13 indexed
  bindings. One texture uses a palette named with an additional `_pl`.
* For playback, parse the archive once with `brres::Archive::parse` and
  call `brres::Clip::load` by resource name. The clip owns the decoded GX
  tracks and applies each resource's loop flag independently. Sample joint
  poses, visibility, texture matrices, masked RGBA registers or PAT0 sampler
  overrides. `brres::read` still borrows the original encoded keys.
  The retail playback test samples all 24,004 tracks at the beginning,
  midpoint and end. It checks lookup and data consistency, not rendered pixels.
* NodeMix skinning, GX display lists, TEV commands and scene object internals
  remain encoded in the borrowed reader.

## World map

`WorldMapPackage::map_layout` joins the ten RouteInfo sections to CS model
bind positions by name. All 628 vertices of the 646 routes have coordinates,
including intermediate nodes. The two W3 models retain separate spaces.
`MapLayout::sample` interpolates graph paths with a uniform Catmull-Rom
curve and stops at transfer links. The curve is a native presentation
choice. Retail movement timing and easing remain unverified.

## Course execution

* `GameBundle::sprite_profiles` borrows the same 483-entry map used for
  course loading. `GameBundle::courses` shares tilesets and environments.
  Each area's `AreaAssets::behavior` resolves ten-bit tile IDs through its
  Pa0–Pa3 slots. The 67 tileset archives contain 17,152 behavior records.
* `course::Object::parameters` exposes the settings word, layer and two
  event numbers. Of 14,592 placements, 654 have an initial event mask and
  20 specify both numbers. The spawner writes byte +7's mask first, then
  +6's when set. `course_package::Actor::spawn_position` applies the signed
  descriptor offsets and converts course Y to world Y.
* `scene::Area::locations_by_id` preserves all 294 block 10 rectangles.
  There are 287 distinct (course file, location ID) pairs.
* `scene::Zone::scenery` resolves both background layers for 375 zones.
  The 627 records reference 105 Object archives. `Scenery::assets` keeps
  the order of the three model slots. `scroll_rates` covers every retail
  rate index. `Zone::camera_limits` exposes the authored vertical pairs
  from 267 records. Camera mode selection remains in the engine.
* `Entrance::world_position` converts the 825 authored anchors to Y-up
  coordinates before action-specific offsets. `exit_only` exposes bit 7.
  Bit 1 is preserved in the raw flags and occurs on 11 placements.
* `scene::Area::paths_by_id` preserves run order. `Path::sample` uses the
  same optional presentation curve as the map in Y-up coordinates. All 55
  runs and 424 nodes are covered. Timing and loop policy belong to the caller.
* `Tileset::animation` finds a sequence by member stem. `Animation::frame`
  borrows a tiled RGB5A3 cell and `frame_rgba` decodes it. Frame durations
  are not in the archives.
* `brfnt::Font::lookup` resolves a character code to sheet coordinates,
  bearing, width and advance, using the alternate glyph for unmapped codes.
  The message test checks text from all 1,485 localized BMG entries against
  each locale's message font. It leaves control tags to the layout engine.

## Audio and archive links

* `brsar::Sequence::event` reads one RSEQ command. `events` walks both
  conditional paths, calls and child tracks once per offset. For the 1,884
  sequence cues, the walk visits 36,943 events including 7,321 note commands,
  counting shared code once per cue. It also checks 2,654 label placements
  across all 109 RSEQ group entries. Random and variable operands remain
  symbolic. This is a static check, independent of playback timing.
* `audio::Bank::voice` joins the selected key and velocity region to its RWAR
  sample. The 61 indexed banks contain 1,485 program slots and 1,827 note
  records. The 76 group placements contain 2,215 note records with repeats.
  `Source::wave_event` follows the RWSD event and note indices for the six
  wave cues. `Resolver::player` exposes the player record for each cue.
* `brstm::Stream::position` maps a sample to its channel block, ADPCM frame
  and in-frame sample, wrapping only the loop region. Retail checks cover
  all 8,696 blocks of 88 streams, including the 64 looping streams.

## File inventory and remaining limits

* The 820 U8 archives comprise Object (432), Stage (214), Layout (63),
  WorldMap (56), MovieDemo (33), US (17), Env (3) and HomeButton2 (2).
* Outside those archives are 215 BIN files (212 recordings and three
  staff rolls), 88 BRSTMs, 15 BREFFs, 15 BREFTs, 12 BRFNTs, seven build
  markers, four compressed RELs, two CSVs, and one each of BNR, BRSAR,
  BRTEX, STR, TPL and TXT.
* The direct members include 926 BIN files (437 tile layers, 261 course
  files, 222 tileset members and six movie tables), 713 TPLs, 518 BRRESs,
  448 BRLANs, 94 BRLYTs, 67 compressed tile textures, 36 BLIGHTs, 36 BLMAPs,
  26 BFOGs, 22 MIDIs, 21 CSVs, ten BTIs, five BWAVs, three each of BDOF,
  BRFNT and BMG, one WT and one PCM. The opening banner's 51 nested
  members are checked separately.
* The 212 replay headers and 261 course files retain unknown fields. The
  six movie tables expose 500 nine-word records each with unknown semantics.
  The 88 stream readers expose track and block layout. Sample decoding is
  separate. `sound_index::Index` reads all four symbol trees. Its
  `group_file` checks group placements against the INFO file directory.
  Of 197 placements, 76 are banks, 109 sequences, one a wave sound file
  and 11 empty group tails. The 77 wave archives contain 44,519 wave
  records counting shared placements. The opening
  banner reader checks envelope lengths without authenticating IMD5 digests.

For the full disc suite, point `NSMBW_EXTRACT` at the directory containing
`DATA/files` and `DATA/sys`, and `NSMBW_SAVE` at a compatible save for the
two read-only save checks. Run `cargo test -p game-files -- --include-ignored`.
Some tests return early without their inputs. The member walk and
`retail_body_census` also accept the files directory directly.
