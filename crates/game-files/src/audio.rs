//! Native index over Sound/wii_mj2d_sound.brsar. Lookups borrow parsed
//! resources, so sounds sharing an RSEQ or RBNK also share its tables.
//! For files in several groups we use the first position listed in INFO,
//! as in [crate::brsar::SoundArchive::file_data].

use crate::brsar::{self, Region, Sequence, Sound, SoundKind, Wave, WaveSound};
use crate::sound_index::{Index, Kind};
use crate::Error;

pub struct Bank<'a> {
    pub instruments: Vec<Region>,
    pub waves: Vec<Wave<'a>>,
}

impl<'a> Bank<'a> {
    /// Missing keys, empty regions and absent samples produce no wave.
    pub fn wave(&self, program: usize, key: u8, velocity: u8) -> Option<&Wave<'a>> {
        let note = self.instruments.get(program)?.note(key, velocity)?;
        self.waves.get(usize::try_from(note.wave).ok()?)
    }
}

pub enum Source<'a> {
    Sequence {
        sequence: &'a Sequence<'a>,
        offset: usize,
        bank_id: u32,
        bank: &'a Bank<'a>,
    },
    Wave {
        sound: &'a WaveSound,
        waves: &'a [Wave<'a>],
    },
    /// Relative to Sound/. Pass the corresponding file to [crate::brstm::parse].
    Stream(&'a str),
}

pub struct Resolved<'a> {
    pub id: u32,
    pub label: Option<&'a str>,
    pub info: &'a Sound,
    pub source: Source<'a>,
}

enum File<'a> {
    Sequence(Sequence<'a>),
    Wave(Vec<WaveSound>, Vec<Wave<'a>>),
    Stream(String),
    Bank(Bank<'a>),
    Unused,
}

fn stream(path: &str) -> Result<File<'static>, Error> {
    let file = path
        .strip_prefix("stream/")
        .and_then(|p| p.strip_suffix(".brstm"));
    if !file.is_some_and(|s| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b" ._-".contains(&b))
    }) {
        return Err(Error("invalid external stream path".into()));
    }
    Ok(File::Stream(path.to_owned()))
}

pub struct Resolver<'a> {
    index: Index<'a>,
    files: Vec<File<'a>>,
}

impl<'a> Resolver<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        let index = Index::parse(data)?;
        let archive = &index.archive;
        let mut files = Vec::with_capacity(archive.files.len());
        for (id, entry) in archive.files.iter().enumerate() {
            let file = if let Some(path) = &entry.external_path {
                stream(path)?
            } else if let Some((file, waves)) = archive.file_data(id as u32)? {
                match file.get(..4).unwrap_or_default() {
                    b"RSEQ" => File::Sequence(brsar::sequence(file)?),
                    b"RBNK" => File::Bank(Bank {
                        instruments: brsar::instruments(file)?,
                        waves: brsar::waves(waves)?,
                    }),
                    b"RWSD" => File::Wave(brsar::wave_sounds(file)?, brsar::waves(waves)?),
                    _ => return Err(Error(format!("unknown sound file {id}"))),
                }
            } else {
                File::Unused
            };
            files.push(file);
        }
        let resolver = Self { index, files };
        for id in 0..resolver.index.archive.sounds.len() {
            if resolver.by_id(id as u32).is_none() {
                return Err(Error(format!(
                    "unresolved file, bank or entry for sound {id}"
                )));
            }
        }
        Ok(resolver)
    }

    /// Sound IDs in INFO are contiguous, starting at zero.
    pub fn sound_count(&self) -> usize {
        self.index.archive.sounds.len()
    }

    pub fn bank(&self, id: u32) -> Option<&Bank<'a>> {
        let entry = self.index.archive.banks.get(id as usize)?;
        match self.files.get(entry.file_id as usize)? {
            File::Bank(bank) => Some(bank),
            _ => None,
        }
    }

    pub fn bank_by_label(&self, label: &str) -> Result<Option<&Bank<'a>>, Error> {
        Ok(self
            .index
            .lookup(Kind::Bank, label)?
            .and_then(|id| self.bank(id)))
    }

    pub fn by_label(&self, label: &str) -> Result<Option<Resolved<'_>>, Error> {
        Ok(self
            .index
            .lookup(Kind::Sound, label)?
            .and_then(|id| self.by_id(id)))
    }

    pub fn by_id(&self, id: u32) -> Option<Resolved<'_>> {
        let a = &self.index.archive;
        let info = a.sounds.get(id as usize)?;
        let file = self.files.get(info.file_id as usize)?;
        let source = link(file, info.kind, |bank_id| self.bank(bank_id))?;
        Some(Resolved {
            id,
            label: a.name(info.name),
            info,
            source,
        })
    }
}

fn link<'a>(
    file: &'a File<'a>,
    kind: SoundKind,
    bank: impl FnOnce(u32) -> Option<&'a Bank<'a>>,
) -> Option<Source<'a>> {
    match (file, kind) {
        (File::Stream(path), SoundKind::Stream) => Some(Source::Stream(path)),
        (
            File::Sequence(sequence),
            SoundKind::Sequence {
                data_offset,
                bank_id,
                ..
            },
        ) => {
            let offset = data_offset as usize;
            sequence.commands.get(offset)?;
            Some(Source::Sequence {
                sequence,
                offset,
                bank_id,
                bank: bank(bank_id)?,
            })
        }
        (File::Wave(sounds, waves), SoundKind::Wave { index, .. }) => Some(Source::Wave {
            sound: sounds.get(index as usize)?,
            waves,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_needs_a_valid_offset_and_bank() {
        let file = File::Sequence(Sequence {
            commands: &[0; 3],
            labels: vec![],
        });
        let kind = |data_offset| SoundKind::Sequence {
            data_offset,
            bank_id: 3,
            alloc_track: 0,
            channel_priority: 0,
            release_priority_fix: 0,
        };
        let bank = Bank {
            instruments: vec![Region::Empty],
            waves: vec![],
        };
        let lookup = |id| (id == 3).then_some(&bank);
        assert!(matches!(
            link(&file, kind(2), lookup),
            Some(Source::Sequence {
                offset: 2,
                bank_id: 3,
                ..
            })
        ));
        assert!(link(&file, kind(3), lookup).is_none());
        assert!(link(&file, kind(0), |_| None).is_none());
        assert!(link(&file, SoundKind::Stream, lookup).is_none());
        assert!(bank.wave(0, 60, 64).is_none());
        assert!(bank.wave(1, 60, 64).is_none());
    }

    #[test]
    fn wave_indices_and_stream_paths_are_checked() {
        let file = File::Wave(
            vec![WaveSound {
                pitch: 1.0,
                pan: 64,
                surround_pan: 0,
                fx_send: [0; 3],
                main_send: 0,
                tracks: vec![],
                notes: vec![],
            }],
            vec![],
        );
        let wave = |index| SoundKind::Wave {
            index,
            alloc_track: 0,
            channel_priority: 0,
            release_priority_fix: 0,
        };
        assert!(matches!(
            link(&file, wave(0), |_| None),
            Some(Source::Wave { .. })
        ));
        assert!(link(&file, wave(1), |_| None).is_none());
        let external = stream("stream/test.32.brstm").unwrap();
        assert!(matches!(
            link(&external, SoundKind::Stream, |_| None),
            Some(Source::Stream("stream/test.32.brstm"))
        ));
        for invalid in [
            "../x.brstm",
            "stream/../x.brstm",
            "stream/..\\x.brstm",
            "stream/.brstm",
            "stream/bad",
        ] {
            assert!(stream(invalid).is_err());
        }
    }

    #[test]
    fn retail_sound_links() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let dir = root.join("Sound");
        let bytes = std::fs::read(dir.join("wii_mj2d_sound.brsar")).unwrap();
        let resolver = Resolver::parse(&bytes).unwrap();
        let mut counts = [0usize; 3];
        let mut streams = std::collections::BTreeSet::new();
        for id in 0..1978 {
            let resolved = resolver.by_id(id).unwrap();
            assert_eq!(
                resolver
                    .by_label(resolved.label.unwrap())
                    .unwrap()
                    .unwrap()
                    .id,
                id
            );
            match resolved.source {
                Source::Sequence {
                    sequence, offset, ..
                } => {
                    assert!(offset < sequence.commands.len());
                    counts[0] += 1;
                }
                Source::Wave { sound, waves } => {
                    assert!(sound
                        .notes
                        .iter()
                        .all(|n| n.wave < 0 || (n.wave as usize) < waves.len()));
                    counts[1] += 1;
                }
                Source::Stream(path) => {
                    if streams.insert(path) {
                        let raw = std::fs::read(dir.join(path)).unwrap();
                        crate::brstm::parse(&raw).unwrap();
                    }
                    counts[2] += 1;
                }
            }
        }
        assert_eq!(counts, [1884, 6, 88]);
        assert_eq!(streams.len(), 85);
        for id in 0..61 {
            let bank = resolver.bank(id).unwrap();
            let label = resolver
                .index
                .archive
                .name(resolver.index.archive.banks[id as usize].name)
                .unwrap();
            assert!(std::ptr::eq(
                bank,
                resolver.bank_by_label(label).unwrap().unwrap()
            ));
        }
        assert!(resolver.by_id(u32::MAX).is_none());
        assert!(resolver.by_label("absent").unwrap().is_none());
    }
}
