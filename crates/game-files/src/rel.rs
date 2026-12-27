//! REL modules (`rels/*.rel.LZ`, unpacked): the header, the sections and the
//! relocations, which a native loader needs to read the pointers in a module's
//! data.
//!
//! The layout and the record types follow the game's linker, `OSLink` and its
//! `Relocate` (`0x801B1960`, `src/runtime/link.rs`). Nothing here places or
//! patches a module: a relocation names its target and its symbol by section
//! and offset.

use crate::{be16, be32, Error};

const HEADER_SIZE: usize = 0x4c;
const NOP: u8 = 201;
const SECTION: u8 = 202;
const END: u8 = 203;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub executable: bool,
    pub size: u32,
    /// Empty for the zero-filled section and for unused entries.
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relocation {
    /// The patched place: a section of this module and an offset in it.
    pub section: u8,
    pub offset: u32,
    /// The `R_PPC_*` type, 0 to 13.
    pub kind: u8,
    /// The symbol's section in the providing module. The linker does not use
    /// it for `main.dol` (module 0).
    pub symbol_section: u8,
    /// Offset in that section; an absolute address for `main.dol`.
    pub addend: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    /// The module that provides the symbols; 0 is `main.dol`.
    pub module: u32,
    pub relocations: Vec<Relocation>,
}

/// A function of the module, as section and offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub section: u8,
    pub offset: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rel {
    pub id: u32,
    pub version: u32,
    /// Where the module's name lies in the separate string table
    /// (`WIIMJ2DNP.str`).
    pub name_offset: u32,
    pub name_size: u32,
    pub bss_size: u32,
    /// `align`, `bssAlign` (version 2 on) and `fixSize` (version 3); else 0.
    pub align: u32,
    pub bss_align: u32,
    pub fix_size: u32,
    pub sections: Vec<Section>,
    pub imports: Vec<Import>,
    pub prolog: Option<Entry>,
    pub epilog: Option<Entry>,
    pub unresolved: Option<Entry>,
}

fn bad(what: impl std::fmt::Display) -> Error {
    Error(format!("rel: {what}"))
}

fn slice(file: &[u8], at: usize, len: usize) -> Result<&[u8], Error> {
    at.checked_add(len)
        .and_then(|end| file.get(at..end))
        .ok_or_else(|| bad(format_args!("{len} bytes at {at:#x} run past the end")))
}

impl Rel {
    /// Reads an unpacked module.
    pub fn parse(file: &[u8]) -> Result<Self, Error> {
        let header = slice(file, 0, 0x40)?;
        let word = |at| be32(header, at);
        let version = word(0x1c);
        if !(1..=3).contains(&version) {
            return Err(bad(format_args!("version {version}")));
        }
        let header_size = [0x40, 0x48, HEADER_SIZE][version as usize - 1];
        let header = slice(file, 0, header_size)?;
        let extra = |at: usize| {
            if at + 4 <= header_size {
                be32(header, at)
            } else {
                0
            }
        };

        let count = word(0x0c) as usize;
        if count > 256 {
            return Err(bad(format_args!("{count} sections")));
        }
        let sections = slice(file, word(0x10) as usize, count * 8)?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|entry| {
                let (raw, size) = (be32(entry, 0), be32(entry, 4));
                let at = (raw & !1) as usize;
                let data = if at == 0 {
                    Vec::new()
                } else {
                    slice(file, at, size as usize)?.to_vec()
                };
                Ok(Section {
                    executable: raw & 1 != 0,
                    size,
                    data,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;

        let (imports_at, imports_size) = (word(0x28) as usize, word(0x2c) as usize);
        if imports_size % 8 != 0 {
            return Err(bad("import table is not whole entries"));
        }
        let imports = slice(file, imports_at, imports_size)?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|entry| {
                Ok(Import {
                    module: be32(entry, 0),
                    relocations: stream(file, be32(entry, 4) as usize, &sections)?,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;

        // A section number of 0 means there is no such function.
        let entry = |section_at: usize, offset_at: usize| {
            let section = header[section_at];
            (section != 0).then(|| Entry {
                section,
                offset: word(offset_at),
            })
        };
        let (prolog, epilog, unresolved) =
            (entry(0x30, 0x34), entry(0x31, 0x38), entry(0x32, 0x3c));
        for e in [prolog, epilog, unresolved].into_iter().flatten() {
            if sections
                .get(usize::from(e.section))
                .is_none_or(|s| e.offset >= s.size)
            {
                return Err(bad("entry point outside its section"));
            }
        }

        Ok(Self {
            id: word(0),
            version,
            name_offset: word(0x14),
            name_size: word(0x18),
            bss_size: word(0x20),
            align: extra(0x40),
            bss_align: extra(0x44),
            fix_size: extra(0x48),
            sections,
            imports,
            prolog,
            epilog,
            unresolved,
        })
    }
}

/// One relocation stream: 8-byte records of a step from the last place, a
/// type, a section and an addend, up to the end record.
fn stream(file: &[u8], mut at: usize, sections: &[Section]) -> Result<Vec<Relocation>, Error> {
    let mut out = Vec::new();
    let mut target = None;
    let mut offset = 0u32;
    loop {
        let record = slice(file, at, 8)?;
        at += 8;
        let (step, kind, section) = (be16(record, 0), record[2], record[3]);
        if kind == END {
            return Ok(out);
        }
        offset = offset.wrapping_add(step.into());
        match kind {
            NOP => {}
            SECTION => {
                if sections
                    .get(usize::from(section))
                    .is_none_or(|s| s.data.is_empty())
                {
                    return Err(bad(format_args!(
                        "relocations for section {section}, which has no bytes"
                    )));
                }
                (target, offset) = (Some(section), 0);
            }
            0..=13 => {
                let target = target.ok_or_else(|| bad("relocation before any section"))?;
                if kind == 0 {
                    continue;
                }
                let width = if (3..=6).contains(&kind) { 2 } else { 4 };
                let size = sections[usize::from(target)].data.len() as u64;
                if u64::from(offset) + width > size {
                    return Err(bad(format_args!(
                        "relocation at {offset:#x} of section {target}"
                    )));
                }
                out.push(Relocation {
                    section: target,
                    offset,
                    kind,
                    symbol_section: section,
                    addend: be32(record, 4),
                });
            }
            _ => return Err(bad(format_args!("relocation type {kind}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(step: u16, kind: u8, section: u8, addend: u32) -> [u8; 8] {
        let [a, b] = step.to_be_bytes();
        let [c, d, e, f] = addend.to_be_bytes();
        [a, b, kind, section, c, d, e, f]
    }

    /// Version 3: section 1 is 16 bytes of code, section 2 the zeroed one.
    fn file() -> Vec<u8> {
        let mut file = vec![0; HEADER_SIZE];
        let mut word =
            |at: usize, value: u32| file[at..at + 4].copy_from_slice(&value.to_be_bytes());
        for (at, value) in [
            (0, 7),
            (0x0c, 3),
            (0x10, 0x4c),
            (0x1c, 3),
            (0x20, 8),
            (0x28, 0x74),
            (0x2c, 8),
            (0x34, 4),
            (0x40, 16),
        ] {
            word(at, value);
        }
        file[0x30] = 1;
        for value in [0u32, 0, 0x64 | 1, 16, 0, 8, 7, 7, 7, 7, 7, 0x7c] {
            file.extend(value.to_be_bytes());
        }
        // 0x4c: three sections; 0x64: section 1; 0x74: the import; 0x7c: its stream.
        for r in [
            record(0, SECTION, 1, 0),
            record(4, 1, 1, 12),
            record(0xffff, NOP, 0, 0),
            record(0, END, 0, 0),
        ] {
            file.extend(r);
        }
        file
    }

    #[test]
    fn sections_and_relocations() {
        let file = file();
        let rel = Rel::parse(&file).unwrap();
        assert_eq!((rel.id, rel.bss_size, rel.align), (7, 8, 16));
        assert_eq!(rel.sections.len(), 3);
        assert!(rel.sections[1].executable);
        assert_eq!(
            (
                rel.sections[1].data.len(),
                rel.sections[2].size,
                rel.sections[2].data.len()
            ),
            (16, 8, 0)
        );
        assert_eq!(
            rel.prolog,
            Some(Entry {
                section: 1,
                offset: 4
            })
        );
        assert_eq!((rel.epilog, rel.unresolved), (None, None));
        assert_eq!(
            rel.imports,
            [Import {
                module: 7,
                relocations: vec![Relocation {
                    section: 1,
                    offset: 4,
                    kind: 1,
                    symbol_section: 1,
                    addend: 12
                }]
            }]
        );
        for end in 0..file.len() {
            assert!(Rel::parse(&file[..end]).is_err(), "cut at {end}");
        }
    }

    /// The four modules of the disc, against each other.
    #[test]
    #[ignore = "needs an extracted game in NSMBW_EXTRACT"]
    fn every_module_of_the_game_reads() {
        let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
        let folder = std::path::Path::new(&root).join("DATA/files/rels");
        let modules: Vec<Rel> = ["d_profileNP", "d_basesNP", "d_enemiesNP", "d_en_bossNP"]
            .iter()
            .map(|name| {
                let packed = std::fs::read(folder.join(format!("{name}.rel.LZ"))).unwrap();
                let data = gx::nintendo_lz::decode(&packed, 64 << 20).unwrap();
                Rel::parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"))
            })
            .collect();
        let mut kinds = std::collections::BTreeMap::new();
        for module in &modules {
            assert!(
                module.prolog.is_some() && module.epilog.is_some() && module.unresolved.is_some()
            );
            for import in &module.imports {
                let provider = modules.iter().find(|m| m.id == import.module);
                assert!(
                    provider.is_some() || import.module == 0,
                    "module {} is not there",
                    import.module
                );
                for r in &import.relocations {
                    *kinds.entry(r.kind).or_insert(0usize) += 1;
                    match provider {
                        Some(p) => assert!(
                            r.addend <= p.sections[usize::from(r.symbol_section)].size,
                            "{r:x?} is outside module {}",
                            p.id
                        ),
                        // `main.dol` lies in the first 16 MB of memory.
                        None => assert!((0x8000_4000..0x8100_0000).contains(&r.addend), "{r:x?}"),
                    }
                }
            }
        }
        println!("relocations by type: {kinds:?}");
        assert_eq!(kinds.keys().copied().collect::<Vec<_>>(), [1, 4, 6, 10]);
        // `docs/REL2ELF.md` counts 198,456; discs differ by a few.
        assert!(kinds.values().sum::<usize>().abs_diff(198_456) < 16);
    }
}
