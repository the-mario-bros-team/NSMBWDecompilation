//! Typed records for the environment blocks framed by [crate::egg].
//! Light and depth-of-field field names follow the BLIGHT and BDOF format
//! tables on mkwiiki.org. The disc's version 2 LTEX has a longer header
//! than the version 0 layout, with eight-byte stages starting at 0x48.

use crate::{array, be16, be32, Error};

const LGHT_TAIL_SIZE: usize = 8;

struct RawRecord {
    body: Vec<u8>,
}

struct RawEnvFile {
    magic: [u8; 4],
    header: Vec<u8>,
    records: Vec<RawRecord>,
    tail: Vec<[u8; LGHT_TAIL_SIZE]>,
}

fn frame_env(data: &[u8]) -> Result<RawEnvFile, Error> {
    let bad = |what: &str| Error(format!("environment file: {what}"));
    let length = data.get(4..8).map(|n| be32(n, 0) as usize);
    let Some(length) = length.filter(|&n| n >= 8 && n <= data.len()) else {
        return Err(bad("length does not fit"));
    };
    let data = &data[..length];
    let magic: [u8; 4] = array(data, 0);
    let (header_end, record_magic) = match &magic {
        b"LMAP" => (0x20, b"LTEX"),
        b"LGHT" => (0x28, b"LOBJ"),
        b"FOGM" => (0x14, b"FOGD"),
        b"PDOF" => {
            return Ok(RawEnvFile {
                magic,
                header: data[8..].to_vec(),
                records: Vec::new(),
                tail: Vec::new(),
            });
        }
        _ => return Err(bad("unknown magic")),
    };
    let header = data
        .get(8..header_end)
        .ok_or_else(|| bad("no header"))?
        .to_vec();
    let mut at = header_end;
    let mut records = Vec::new();
    for _ in 0..be16(data, 0x10) {
        let head = data
            .get(at..at + 8)
            .ok_or_else(|| bad("record past the end"))?;
        let size = be32(head, 4) as usize;
        if head[..4] != record_magic[..] || size < 8 {
            return Err(bad("not a record"));
        }
        let body = data
            .get(at + 8..at + size)
            .ok_or_else(|| bad("record past the end"))?;
        records.push(RawRecord {
            body: body.to_vec(),
        });
        at += size;
    }
    let tail_count = if &magic == b"LGHT" {
        usize::from(be16(data, 0x12))
    } else {
        0
    };
    if data.len() - at != tail_count * LGHT_TAIL_SIZE {
        return Err(bad("bytes left over"));
    }
    let tail = data[at..]
        .chunks_exact(LGHT_TAIL_SIZE)
        .map(|e| array(e, 0))
        .collect();
    Ok(RawEnvFile {
        magic,
        header,
        records,
        tail,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Environment {
    Lighting {
        black: [u8; 4],
        lights: Vec<Light>,
        ambient: Vec<[u8; 4]>,
    },
    LightMap(Vec<Texture>),
    Fog(Vec<Fog>),
    DepthOfField(DepthOfField),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub angle_function: u8,
    pub distance_function: u8,
    pub coordinate_system: u8,
    pub kind: u8,
    pub ambient_index: u16,
    pub flags: u16,
    pub origin: [f32; 3],
    pub destination: [f32; 3],
    pub unk_30: f32,
    pub color: [u8; 4],
    pub map_color: [u8; 4],
    pub cutoff: f32,
    pub reference_distance: f32,
    pub reference_brightness: f32,
    pub shift_index: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub name: Vec<u8>,
    pub unk_12: [u8; 2],
    pub unk_34: [u8; 20],
    pub stages: Vec<Stage>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub intensity: f32,
    pub gradient: u8,
    pub unk_05: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
    pub start: f32,
    pub end: f32,
    pub color: [u8; 4],
    pub kind: u8,
    pub unk_25: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthOfField {
    pub flags: u16,
    pub inverse_alpha: u8,
    pub alpha: u8,
    pub draw_mode: u8,
    pub draw_amount: u8,
    pub curve: u8,
    pub distance: f32,
    pub range: f32,
    pub unk_20: f32,
    pub expand: f32,
    pub scroll: [f32; 2],
    pub indirect_scale: [f32; 2],
    pub scale: [f32; 2],
}

fn float(b: &[u8], at: usize) -> f32 {
    f32::from_bits(be32(b, at))
}

fn vector<const N: usize>(b: &[u8], at: usize) -> [f32; N] {
    std::array::from_fn(|i| float(b, at + 4 * i))
}

// egg removes the first eight bytes (magic and size) of each record.
fn light(record: &RawRecord) -> Result<Light, Error> {
    let b = &record.body;
    if b.len() != 0x48 || b[0] != 2 {
        return Err(Error("expected version 2 LOBJ of size 0x50".into()));
    }
    Ok(Light {
        angle_function: b[8],
        distance_function: b[9],
        coordinate_system: b[10],
        kind: b[11],
        ambient_index: be16(b, 12),
        flags: be16(b, 14),
        origin: vector(b, 0x10),
        destination: vector(b, 0x1c),
        unk_30: float(b, 0x28),
        color: array(b, 0x2c),
        map_color: array(b, 0x30),
        cutoff: float(b, 0x34),
        reference_distance: float(b, 0x38),
        reference_brightness: float(b, 0x3c),
        shift_index: be16(b, 0x44),
    })
}

fn texture(record: &RawRecord) -> Result<Texture, Error> {
    let b = &record.body;
    if b.len() < 0x40 || b[0] != 2 || b.len() != 0x40 + usize::from(be16(b, 8)) * 8 {
        return Err(Error("invalid version 2 LTEX stage table".into()));
    }
    let name = &b[12..44];
    Ok(Texture {
        name: name.iter().copied().take_while(|&c| c != 0).collect(),
        unk_12: array(b, 10),
        unk_34: array(b, 0x2c),
        stages: b[0x40..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|s| Stage {
                intensity: float(s, 0),
                gradient: s[4],
                unk_05: array(s, 5),
            })
            .collect(),
    })
}

fn fog(record: &RawRecord) -> Result<Fog, Error> {
    let b = &record.body;
    if b.len() != 0x28 || b[0] != 0 {
        return Err(Error("expected version 0 FOGD of size 0x30".into()));
    }
    Ok(Fog {
        start: float(b, 8),
        end: float(b, 12),
        color: array(b, 0x18),
        kind: b[0x1c],
        unk_25: b[0x1d],
    })
}

fn block(file: RawEnvFile) -> Result<Environment, Error> {
    let b = &file.header;
    match &file.magic {
        b"LGHT" if b[0] == 2 => Ok(Environment::Lighting {
            black: array(b, 12),
            lights: file.records.iter().map(light).collect::<Result<_, _>>()?,
            ambient: file.tail.iter().map(|entry| array(entry, 0)).collect(),
        }),
        b"LMAP" if b[0] == 0 => Ok(Environment::LightMap(
            file.records.iter().map(texture).collect::<Result<_, _>>()?,
        )),
        b"FOGM" if b[0] == 0 => Ok(Environment::Fog(
            file.records.iter().map(fog).collect::<Result<_, _>>()?,
        )),
        b"PDOF" if b.len() == 0x48 && b[0] == 0 => Ok(Environment::DepthOfField(DepthOfField {
            flags: be16(b, 8),
            inverse_alpha: b[10],
            alpha: b[11],
            draw_mode: b[12],
            draw_amount: b[13],
            curve: b[14],
            distance: float(b, 0x10),
            range: float(b, 0x14),
            unk_20: float(b, 0x18),
            expand: float(b, 0x1c),
            scroll: vector(b, 0x20),
            indirect_scale: vector(b, 0x28),
            scale: vector(b, 0x30),
        })),
        _ => Err(Error("unsupported environment version or size".into())),
    }
}

/// Read every block of a .blight, .blmap, .bfog or .bdof member. In
/// particular, WaterScene.blight contains two consecutive lighting blocks.
pub fn parse(mut data: &[u8]) -> Result<Vec<Environment>, Error> {
    let mut blocks = Vec::new();
    loop {
        if data.len() < 8 || be32(data, 4) < 8 {
            return Err(Error("short environment block".into()));
        }
        let (head, rest) = data
            .split_at_checked(be32(data, 4) as usize)
            .ok_or_else(|| Error("truncated environment block".into()))?;
        blocks.push(block(frame_env(head)?)?);
        if rest.is_empty() {
            return Ok(blocks);
        }
        data = rest;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(magic: &[u8; 4], size: usize) -> Vec<u8> {
        let mut b = vec![0; size];
        b[..4].copy_from_slice(magic);
        b[4..8].copy_from_slice(&(size as u32).to_be_bytes());
        b
    }

    #[test]
    fn lighting_reads_both_blocks_and_ambient_colors() {
        let mut b = file(b"LGHT", 0x28 + 0x50 + 8);
        b[8] = 2;
        b[17] = 1;
        b[19] = 1;
        let mut obj = file(b"LOBJ", 0x50);
        obj[8] = 2;
        obj[0x18..0x1c].copy_from_slice(&(-1.5f32).to_be_bytes());
        obj[0x34..0x38].copy_from_slice(&[8, 7, 6, 5]);
        b[0x28..0x78].copy_from_slice(&obj);
        b[0x78..0x7c].copy_from_slice(&[1, 2, 3, 4]);
        let data = [b.clone(), b.clone()].concat();
        let blocks = parse(&data).unwrap();
        assert_eq!(blocks.len(), 2);
        let Environment::Lighting {
            lights, ambient, ..
        } = &blocks[1]
        else {
            panic!()
        };
        assert_eq!(lights[0].origin, [-1.5, 0.0, 0.0]);
        assert_eq!(lights[0].color, [8, 7, 6, 5]);
        assert_eq!(ambient.as_slice(), &[[1, 2, 3, 4]]);
        for end in 0..data.len() {
            if end != b.len() {
                assert!(parse(&data[..end]).is_err(), "cut at {end}");
            }
        }
        b[0x30] = 1;
        assert!(parse(&b).is_err());
    }

    #[test]
    fn texture_stage_count_must_match_payload() {
        let mut b = file(b"LMAP", 0x20 + 0x50);
        b[17] = 1;
        let mut tex = file(b"LTEX", 0x50);
        tex[8] = 2;
        tex[17] = 1;
        tex[20..24].copy_from_slice(b"lamp");
        tex[0x48..0x4c].copy_from_slice(&0.25f32.to_be_bytes());
        tex[0x4c] = 6;
        b[0x20..].copy_from_slice(&tex);
        let blocks = parse(&b).unwrap();
        let Environment::LightMap(textures) = &blocks[0] else {
            panic!()
        };
        assert_eq!(textures[0].name, b"lamp");
        assert_eq!(textures[0].stages[0].intensity, 0.25);
        assert_eq!(textures[0].stages[0].gradient, 6);
        b[0x31] = 2;
        assert!(parse(&b).is_err());
    }

    #[test]
    fn fog_and_depth_use_big_endian_floats() {
        let mut b = file(b"FOGM", 0x14 + 0x30);
        b[17] = 1;
        let mut fog = file(b"FOGD", 0x30);
        fog[16..20].copy_from_slice(&100.0f32.to_be_bytes());
        fog[36] = 10;
        b[0x14..].copy_from_slice(&fog);
        let blocks = parse(&b).unwrap();
        let Environment::Fog(entries) = &blocks[0] else {
            panic!()
        };
        assert_eq!(entries[0].start, 100.0);
        assert_eq!(entries[0].kind, 10);
        let mut dof = file(b"PDOF", 0x50);
        dof[0x18..0x1c].copy_from_slice(&800.0f32.to_be_bytes());
        let blocks = parse(&dof).unwrap();
        let Environment::DepthOfField(depth) = &blocks[0] else {
            panic!()
        };
        assert_eq!(depth.distance, 800.0);
        assert!(parse(&file(b"PDOF", 8)).is_err());
    }

    #[test]
    fn retail_environments() {
        let Some(root) = std::env::var_os("NSMBW_EXTRACT") else {
            return;
        };
        let root = std::path::PathBuf::from(root);
        let Some(dir) = [root.join("DATA/files"), root.join("files"), root]
            .into_iter()
            .map(|p| p.join("Env"))
            .find(|p| p.is_dir())
        else {
            return;
        };
        let mut counts = [0usize; 5];
        for name in ["Env_course.arc", "Env_movie.arc", "Env_world.arc"] {
            let arc = std::fs::read(dir.join(name)).unwrap();
            for (path, data) in crate::archive_files(arc).unwrap() {
                if !matches!(
                    path.rsplit('.').next(),
                    Some("blight" | "blmap" | "bfog" | "bdof")
                ) {
                    continue;
                }
                for block in parse(&data).unwrap_or_else(|e| panic!("{path}: {e}")) {
                    match block {
                        Environment::Lighting { lights, .. } => counts[0] += lights.len(),
                        Environment::LightMap(textures) => {
                            counts[1] += textures.len();
                            counts[2] += textures.iter().map(|t| t.stages.len()).sum::<usize>();
                        }
                        Environment::Fog(entries) => counts[3] += entries.len(),
                        Environment::DepthOfField(_) => counts[4] += 1,
                    }
                }
            }
        }
        assert_eq!(counts, [1332, 720, 92160, 832, 3]);
    }
}
