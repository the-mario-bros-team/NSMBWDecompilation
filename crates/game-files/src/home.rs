//! The HOME menu's own files, `HomeButton2/`:
//!
//! * `home.csv`, `home_nosave.csv`: its dialog messages ([`messages`]).
//! * `config.txt`: its layout ([`Config`]).
//! * `HomeButtonSe.arc`: the menu sounds, a synthesiser bank (`wt/*.wt`,
//!   [`Bank`]), the bank's samples (`wt/*.pcm`) and one MIDI file per sound
//!   (`midi/*.mid`, [`Sequence`]).
//! * `SpeakerSe.arc`: the Wii Remote speaker sounds, `*.bwav` ([`speaker`]).
//!
//! Field names follow what the `hbmsyn_*` and `hbmseq_*` functions of
//! `src/ui/lyt.rs` and the dialog functions of `src/ui/menu.rs` do with them.

use crate::{array, be16, be32, Error};

/// The strings of a message table, row by row: UTF-16 text, big-endian, each
/// string in double quotes (`dialog_split_quoted`, `0x80175EE0`, takes what
/// stands between quotes and nothing else). A row here ends at a line break
/// outside quotes. The disc's files hold ten strings in each of four rows.
pub fn messages(data: &[u8]) -> Result<Vec<Vec<String>>, Error> {
    if !data.len().is_multiple_of(2) {
        return Err(Error("message table of odd length".into()));
    }
    let units: Vec<u16> = data.as_chunks::<2>().0.iter().map(|u| be16(u, 0)).collect();
    let units = units.strip_prefix(&[0xfeff]).unwrap_or(&units);
    let mut rows = vec![Vec::new()];
    let mut open = None;
    for (i, &unit) in units.iter().enumerate() {
        match (unit, open) {
            (0x22, None) => open = Some(i + 1),
            (0x22, Some(start)) => {
                let text = String::from_utf16(&units[start..i])
                    .map_err(|_| Error("message table: broken surrogate pair".into()))?;
                rows.last_mut().expect("one row").push(text);
                open = None;
            }
            (0x0a, None) => rows.push(Vec::new()),
            _ => {}
        }
    }
    if open.is_some() {
        return Err(Error("message table ends inside a string".into()));
    }
    rows.retain(|r| !r.is_empty());
    Ok(rows)
}

/// `config.txt` (`dialog_parse_entry`, `0x80175D70`): two names and then a
/// list of switches, all separated by commas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub unk_name_0: String,
    pub unk_name_1: String,
    /// A field is on when it starts with `1`.
    pub flags: Vec<bool>,
}

impl Config {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let data = data.split(|&b| b == 0).next().unwrap_or(data);
        let mut fields = data.split(|&b| b == b',');
        let (Some(first), Some(second)) = (fields.next(), fields.next()) else {
            return Err(Error("config without two names".into()));
        };
        let name = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        Ok(Self {
            unk_name_0: name(first),
            unk_name_1: name(second),
            flags: fields.map(|f| f.first() == Some(&b'1')).collect(),
        })
    }
}

/// A speaker sound: bare 16-bit samples, which `remote_spk_update_speaker`
/// (`0x80173A30`) scales, encodes and sends 40 at a time.
pub fn speaker(data: &[u8]) -> Result<Vec<i16>, Error> {
    if !data.len().is_multiple_of(2) {
        return Err(Error("speaker sound of odd length".into()));
    }
    Ok(data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|s| be16(s, 0) as i16)
        .collect())
}

const BANK_TABLES: usize = 6;
const PROGRAM_SIZE: usize = 128 * 2;
const REGION_SIZE: usize = 0x18;
const ARTICULATION_SIZE: usize = 0x50;
const SAMPLE_SIZE: usize = 0x10;
const ADPCM_SIZE: usize = 0x2e;
/// A program's key without a region.
const NO_REGION: u16 = 0xffff;
/// An articulation value that is not set.
pub const UNSET: i32 = i32::MIN;

/// The region of each of the 128 keys (`hbmsyn_note_on`, `0x80192E60`).
pub type Program = [Option<u16>; 128];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// The key at which the sample plays at its own rate
    /// (`hbmsyn_setup_pitch`, `0x80193850`).
    pub unity_key: u8,
    pub unk_1: u8,
    /// Added to the pitch, in cents.
    pub tune: i16,
    /// Added to the volume (`hbmsyn_setup_volume`, `0x80193600`); the mixer
    /// takes the sum's top half.
    pub attenuation: i32,
    /// In samples from the sample's start. Both zero: the sample plays once
    /// (`hbmsyn_setup_adpcm`, `0x801939C0`).
    pub loop_start: u32,
    pub loop_length: u32,
    pub articulation: usize,
    pub sample: usize,
}

/// Volume envelope (`hbmsyn_setup_volume_envelope`, `0x80193220`). A value is
/// [`UNSET`] when the sound has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Articulation {
    /// Offsets 0 to 0x18; the envelope does not read them.
    pub unk_0: [u8; 0x18],
    pub attack: i32,
    pub decay: i32,
    /// The level decay stops at.
    pub sustain: i32,
    pub release: i32,
    /// Added to `attack`, weighted by the note's velocity.
    pub velocity_to_attack: i32,
    /// Added to `decay`, weighted by the note's key.
    pub key_to_decay: i32,
    pub unk_30: [u8; 0x20],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Adpcm {
    pub coefficients: [i16; 16],
    pub gain: u16,
    pub predictor_scale: u16,
    pub history: [i16; 2],
    pub loop_predictor_scale: u16,
    pub loop_history: [i16; 2],
}

/// The sample formats `hbmsyn_setup_sample` (`0x80193E00`) tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Adpcm(Adpcm),
    Pcm16,
    Pcm8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub format: Format,
    /// Samples per second.
    pub rate: u16,
    /// Where it starts in the `.pcm` file, in the format's own unit: nibbles
    /// for ADPCM, else samples.
    pub offset: u32,
    /// In samples.
    pub length: u32,
}

impl Sample {
    /// The sample's part of the `.pcm` file.
    pub fn data<'a>(&self, pcm: &'a [u8]) -> Option<&'a [u8]> {
        let (offset, length) = (self.offset as usize, self.length as usize);
        let (start, size) = match self.format {
            // Frames of 8 bytes: a header byte and 14 samples.
            Format::Adpcm(_) => (
                offset / 2,
                length / 14 * 8
                    + match length % 14 {
                        0 => 0,
                        rest => 1 + rest.div_ceil(2),
                    },
            ),
            Format::Pcm16 => (offset * 2, length * 2),
            Format::Pcm8 => (offset, length),
        };
        pcm.get(start..start.checked_add(size)?)
    }
}

/// A `.wt` bank: six offsets, then the tables they point at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bank {
    /// The table of the first offset. In the disc's file it is empty (the
    /// second offset is the same); no function read so far uses it.
    pub unk_programs: Vec<Program>,
    /// Indexed by MIDI program number.
    pub programs: Vec<Program>,
    pub regions: Vec<Region>,
    pub articulations: Vec<Articulation>,
    pub samples: Vec<Sample>,
}

impl Bank {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let bad = |what: &str| Error(format!("sound bank: {what}"));
        if data.len() < BANK_TABLES * 4 {
            return Err(bad("no header"));
        }
        let mut at = [0; BANK_TABLES + 1];
        for (i, offset) in at.iter_mut().enumerate().take(BANK_TABLES) {
            *offset = be32(data, i * 4) as usize;
        }
        at[BANK_TABLES] = data.len();
        if at[0] < BANK_TABLES * 4 || !at.is_sorted() {
            return Err(bad("tables out of order"));
        }
        let table = |i: usize, size: usize| {
            let bytes = data
                .get(at[i]..at[i + 1])
                .ok_or_else(|| bad("table past the end"))?;
            if bytes.len() % size != 0 {
                return Err(bad("table size"));
            }
            Ok(bytes.chunks_exact(size))
        };
        let program = |p: &[u8]| -> Program {
            std::array::from_fn(|key| Some(be16(p, key * 2)).filter(|&r| r != NO_REGION))
        };
        let adpcm: Vec<Adpcm> = table(5, ADPCM_SIZE)?
            .map(|a| Adpcm {
                coefficients: std::array::from_fn(|i| be16(a, i * 2) as i16),
                gain: be16(a, 0x20),
                predictor_scale: be16(a, 0x22),
                history: [be16(a, 0x24) as i16, be16(a, 0x26) as i16],
                loop_predictor_scale: be16(a, 0x28),
                loop_history: [be16(a, 0x2a) as i16, be16(a, 0x2c) as i16],
            })
            .collect();
        let samples: Vec<Sample> = table(4, SAMPLE_SIZE)?
            .map(|s| {
                let format = match be16(s, 0) {
                    0 => Format::Adpcm(
                        *adpcm
                            .get(usize::from(be16(s, 0xc)))
                            .ok_or_else(|| bad("ADPCM index"))?,
                    ),
                    1 => Format::Pcm16,
                    2 => Format::Pcm8,
                    _ => return Err(bad("sample format")),
                };
                Ok(Sample {
                    format,
                    rate: be16(s, 2),
                    offset: be32(s, 4),
                    length: be32(s, 8),
                })
            })
            .collect::<Result<_, _>>()?;
        let articulations: Vec<Articulation> = table(3, ARTICULATION_SIZE)?
            .map(|a| Articulation {
                unk_0: array(a, 0),
                attack: be32(a, 0x18) as i32,
                decay: be32(a, 0x1c) as i32,
                sustain: be32(a, 0x20) as i32,
                release: be32(a, 0x24) as i32,
                velocity_to_attack: be32(a, 0x28) as i32,
                key_to_decay: be32(a, 0x2c) as i32,
                unk_30: array(a, 0x30),
            })
            .collect();
        let regions: Vec<Region> = table(2, REGION_SIZE)?
            .map(|r| {
                let region = Region {
                    unity_key: r[0],
                    unk_1: r[1],
                    tune: be16(r, 2) as i16,
                    attenuation: be32(r, 4) as i32,
                    loop_start: be32(r, 8),
                    loop_length: be32(r, 0xc),
                    articulation: be32(r, 0x10) as usize,
                    sample: be32(r, 0x14) as usize,
                };
                if region.articulation >= articulations.len() || region.sample >= samples.len() {
                    return Err(bad("region index"));
                }
                Ok(region)
            })
            .collect::<Result<_, _>>()?;
        let unk_programs: Vec<Program> = table(0, PROGRAM_SIZE)?.map(program).collect();
        let programs: Vec<Program> = table(1, PROGRAM_SIZE)?.map(program).collect();
        let mut keys = unk_programs.iter().chain(&programs).flatten().flatten();
        if keys.any(|&r| usize::from(r) >= regions.len()) {
            return Err(bad("key's region"));
        }
        Ok(Self {
            unk_programs,
            programs,
            regions,
            articulations,
            samples,
        })
    }

    /// The region a program plays for a key.
    pub fn region(&self, program: u8, key: u8) -> Option<&Region> {
        let index = (*self
            .programs
            .get(usize::from(program))?
            .get(usize::from(key))?)?;
        self.regions.get(usize::from(index))
    }
}

/// What one event of a track does. `hbmsyn_midi_in` (`0x80193090`) acts on
/// notes, controllers and programs; `hbmseq_run_event` (`0x80193FF0`) on the
/// tempo and the end of a track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A channel message: its status byte and its one or two data bytes (the
    /// second is zero for program change and channel pressure).
    Channel {
        status: u8,
        data: [u8; 2],
    },
    /// Microseconds per quarter note.
    Tempo(u32),
    EndOfTrack,
    Meta {
        tag: u8,
        data: Vec<u8>,
    },
    Sysex(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Ticks since the event before.
    pub delta: u32,
    pub kind: Kind,
}

/// A standard MIDI file (`hbmseq_read_header`, `0x801943E0`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequence {
    pub format: u16,
    /// Ticks per quarter note.
    pub division: u16,
    pub tracks: Vec<Vec<Event>>,
}

impl Sequence {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let mut file = Cursor(data);
        let (tag, header) = file.chunk()?;
        if tag != *b"MThd" || header.len() < 6 {
            return Err(Error("not a MIDI file".into()));
        }
        let (format, count) = (be16(header, 0), be16(header, 2));
        let mut tracks = Vec::new();
        while tracks.len() < usize::from(count) {
            // Other chunks are stepped over (`hbmseq_init_tracks`).
            let (tag, body) = file.chunk()?;
            if tag == *b"MTrk" {
                tracks.push(events(Cursor(body))?);
            }
        }
        Ok(Self {
            format,
            division: be16(header, 4),
            tracks,
        })
    }
}

fn events(mut track: Cursor<'_>) -> Result<Vec<Event>, Error> {
    let mut events = Vec::new();
    let mut running = 0;
    while !track.0.is_empty() {
        let delta = track.varlen()?;
        let mut status = running;
        if track.0.first().is_some_and(|&b| b > 0x7f) {
            status = track.byte()?;
            running = status;
        }
        let kind = match status {
            0xf0 | 0xf7 => {
                let length = track.varlen()?;
                Kind::Sysex(track.take(length as usize)?.to_vec())
            }
            0xff => {
                let tag = track.byte()?;
                let length = track.varlen()?;
                let data = track.take(length as usize)?;
                match (tag, data) {
                    (0x2f, _) => Kind::EndOfTrack,
                    (0x51, &[a, b, c]) => Kind::Tempo(u32::from_be_bytes([0, a, b, c])),
                    _ => Kind::Meta {
                        tag,
                        data: data.to_vec(),
                    },
                }
            }
            0x80..=0xef => {
                let one = matches!(status & 0xf0, 0xc0 | 0xd0);
                let first = track.byte()?;
                let second = if one { 0 } else { track.byte()? };
                Kind::Channel {
                    status,
                    data: [first, second],
                }
            }
            _ => return Err(Error(format!("MIDI status {status:#04x}"))),
        };
        let end = kind == Kind::EndOfTrack;
        events.push(Event { delta, kind });
        if end {
            break;
        }
    }
    Ok(events)
}

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (head, rest) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| Error("MIDI file cut short".into()))?;
        self.0 = rest;
        Ok(head)
    }

    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }

    fn chunk(&mut self) -> Result<([u8; 4], &'a [u8]), Error> {
        let head = self.take(8)?;
        Ok((array(head, 0), self.take(be32(head, 4) as usize)?))
    }

    /// Seven bits to a byte, the top bit set on all but the last.
    fn varlen(&mut self) -> Result<u32, Error> {
        let mut value = 0u32;
        for _ in 0..4 {
            let byte = self.byte()?;
            value = value << 7 | u32::from(byte & 0x7f);
            if byte < 0x80 {
                return Ok(value);
            }
        }
        Err(Error("MIDI number too long".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(u16::to_be_bytes).collect()
    }

    #[test]
    fn message_strings_and_rows() {
        let table = utf16("\u{feff}\"a\r\nb\"\t\"\u{63a5}\" \t\"\"\r\n\"c\"\r\n");
        assert_eq!(
            messages(&table).unwrap(),
            [vec!["a\r\nb", "\u{63a5}", ""], vec!["c"]]
        );
        assert!(messages(&utf16("\"open")).is_err());
        assert!(messages(b"\0").is_err());
    }

    #[test]
    fn config_and_speaker() {
        let config = Config::parse(b"a.brlyt,a,1,0").unwrap();
        assert_eq!(
            (config.unk_name_0.as_str(), config.unk_name_1.as_str()),
            ("a.brlyt", "a")
        );
        assert_eq!(config.flags, [true, false]);
        assert!(Config::parse(b"one").is_err());
        assert_eq!(speaker(&[0xff, 0x8f, 0, 0x23]).unwrap(), [-113, 35]);
    }

    #[test]
    fn sequence_events() {
        let track = [
            0, 0xff, 0x51, 3, 7, 0xa1, 0x20, // tempo
            0, 0xc0, 5, // program
            0x81, 0x3f, 0x90, 60, 127, // note on after 191 ticks
            1, 60, 0, // running status
            0, 0xf0, 1, 9, // sysex
            0, 0xff, 0x2f, 0,    // end
            0xee, // not read
        ];
        let mut file = b"MThd\0\0\0\x06\0\0\0\x01\0\x30JUNK\0\0\0\x01xMTrk".to_vec();
        file.extend((track.len() as u32).to_be_bytes());
        file.extend(track);
        let sequence = Sequence::parse(&file).unwrap();
        assert_eq!(
            (sequence.format, sequence.division, sequence.tracks.len()),
            (0, 0x30, 1)
        );
        let kinds: Vec<_> = sequence.tracks[0]
            .iter()
            .map(|e| (e.delta, e.kind.clone()))
            .collect();
        let channel = |status, a, b| Kind::Channel {
            status,
            data: [a, b],
        };
        assert_eq!(
            kinds,
            [
                (0, Kind::Tempo(500_000)),
                (0, channel(0xc0, 5, 0)),
                (191, channel(0x90, 60, 127)),
                (1, channel(0x90, 60, 0)),
                (0, Kind::Sysex(vec![9])),
                (0, Kind::EndOfTrack),
            ]
        );
        assert!(Sequence::parse(&file[..file.len() - 3]).is_err());
    }

    /// One ADPCM and one PCM16 sample, one region and one program.
    fn bank() -> Vec<u8> {
        let at: [usize; 6] = [
            24,
            24,
            24 + 256,
            24 + 256 + 24,
            24 + 256 + 24 + 80,
            24 + 256 + 24 + 80 + 32,
        ];
        let mut data: Vec<u8> = at.iter().flat_map(|&o| (o as u32).to_be_bytes()).collect();
        data.extend(
            (0..128u16).flat_map(|key| if key == 60 { 0u16 } else { NO_REGION }.to_be_bytes()),
        );
        data.extend([60, 0, 0xff, 0xfe]);
        data.extend(
            [-5i32 as u32, 0, 0, 0, 1]
                .iter()
                .flat_map(|v| v.to_be_bytes()),
        );
        let mut articulation = [0; ARTICULATION_SIZE];
        articulation[0x18..0x1c].copy_from_slice(&UNSET.to_be_bytes());
        data.extend(articulation);
        for (format, offset, length) in [(0u16, 16u32, 30u32), (1, 2, 3)] {
            data.extend([format, 32000].iter().flat_map(|v| v.to_be_bytes()));
            data.extend([offset, length, 0].iter().flat_map(|v| v.to_be_bytes()));
        }
        let mut adpcm = [0; ADPCM_SIZE];
        adpcm[0x23] = 7;
        data.extend(adpcm);
        data
    }

    #[test]
    fn bank_tables() {
        let data = bank();
        let bank = Bank::parse(&data).unwrap();
        assert!(bank.unk_programs.is_empty());
        let region = bank.region(0, 60).unwrap();
        assert_eq!(
            (region.tune, region.attenuation, region.sample),
            (-2, -5, 1)
        );
        assert_eq!(bank.region(0, 61), None);
        assert_eq!(bank.articulations[0].attack, UNSET);
        let pcm = [0; 64];
        assert!(matches!(bank.samples[0].format, Format::Adpcm(a) if a.predictor_scale == 7));
        // Two whole frames and two samples of a third, from byte 8.
        assert_eq!(bank.samples[0].data(&pcm).unwrap().len(), 18);
        assert_eq!(bank.samples[1].data(&pcm).unwrap().len(), 6);
        assert_eq!(bank.samples[1].data(&pcm[..9]), None);
        for cut in [0, 23, data.len() - 1] {
            assert!(Bank::parse(&data[..cut]).is_err());
        }
    }

    #[test]
    #[ignore = "needs an extracted game in NSMBW_EXTRACT"]
    fn every_home_menu_file_of_the_game_reads() {
        let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
        let folder = std::path::Path::new(&root).join("DATA/files/HomeButton2");
        let read = |name: &str| std::fs::read(folder.join(name)).unwrap();
        for name in ["home.csv", "home_nosave.csv"] {
            let rows = messages(&read(name)).unwrap();
            assert_eq!(
                rows.iter().map(Vec::len).collect::<Vec<_>>(),
                [10; 4],
                "{name}"
            );
        }
        assert_eq!(
            Config::parse(&read("config.txt")).unwrap().flags,
            [true, true]
        );
        let voices = crate::archive_files(read("SpeakerSe.arc")).unwrap();
        for (name, data) in &voices {
            assert!(
                name.ends_with(".bwav") && !speaker(data).unwrap().is_empty(),
                "{name}"
            );
        }
        let sounds = crate::archive_files(read("HomeButtonSe.arc")).unwrap();
        let member = |end: &str| {
            &sounds
                .iter()
                .find(|(name, _)| name.ends_with(end))
                .unwrap()
                .1
        };
        let bank = Bank::parse(member(".wt")).unwrap();
        let pcm = member(".pcm");
        let mut used = 0;
        for sample in &bank.samples {
            let data = sample.data(pcm).expect("sample inside the .pcm");
            used = used.max(data.as_ptr() as usize - pcm.as_ptr() as usize + data.len());
            if let Format::Adpcm(adpcm) = sample.format {
                // The first frame's header is the stored predictor and scale.
                assert_eq!(u16::from(data[0]), adpcm.predictor_scale);
            }
        }
        // The last sample ends with the file.
        assert_eq!(used, pcm.len());
        let (mut sequences, mut notes) = (0, 0);
        for (name, data) in sounds.iter().filter(|(name, _)| name.ends_with(".mid")) {
            let sequence = Sequence::parse(data).unwrap();
            sequences += 1;
            let mut programs = [0; 16];
            for event in sequence.tracks.iter().flatten() {
                let Kind::Channel { status, data } = event.kind else {
                    continue;
                };
                let channel = usize::from(status & 15);
                match status & 0xf0 {
                    0xc0 => programs[channel] = data[0],
                    0x90 if data[1] != 0 => {
                        notes += 1;
                        assert!(
                            bank.region(programs[channel], data[0]).is_some(),
                            "{name}: no region"
                        );
                    }
                    _ => {}
                }
            }
            assert_eq!(
                sequence.tracks[0].last().unwrap().kind,
                Kind::EndOfTrack,
                "{name}"
            );
        }
        println!(
            "{} speaker sounds, {} samples, {sequences} sequences, {notes} notes",
            voices.len(),
            bank.samples.len()
        );
        assert_eq!((voices.len(), sequences), (5, 22));
    }
}
