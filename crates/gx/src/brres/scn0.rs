//! Native, owned reader for SCN0 scene settings: light sets, ambient lights,
//! lights and cameras.
//!
//! The game's scene files hold no fog, so a clip with one is rejected.
//!
//! Layout facts: zeldaret/ss (CC0-1.0),
//! `include/nw4r/g3d/res/g3d_res{anmscn,anmamblight,anmlight,anmcamera,lightset}.h`
//! and the matching `src/nw4r/g3d/res/*.cpp` at commit
//! 9c3c480b245295475919a8192e9cafd37f5d84f2.

use super::anim::{curve, get, get_half, BoolCurve, ColorCurve, Curve};
use super::{half, pooled_name, relative, word, Archive, Dictionary, Error, Member};

/// Up to eight lights and one ambient light, by name.
#[derive(Clone, Debug)]
pub struct Scn0LightSet {
    pub name: Box<[u8]>,
    pub ref_number: u32,
    pub ambient: Option<Box<[u8]>>,
    pub lights: Vec<Box<[u8]>>,
}

#[derive(Clone, Debug)]
pub struct Scn0Ambient {
    pub name: Box<[u8]>,
    pub ref_number: u32,
    pub sets_color: bool,
    pub sets_alpha: bool,
    pub color: ColorCurve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    Point,
    Directional,
    Spot,
}

#[derive(Clone, Debug)]
pub struct Scn0Light {
    pub name: Box<[u8]>,
    pub ref_number: u32,
    pub kind: LightKind,
    pub enabled: BoolCurve,
    pub sets_color: bool,
    pub sets_alpha: bool,
    pub position: [Curve; 3],
    pub color: ColorCurve,
    /// The point a spot or directional light faces.
    pub aim: [Curve; 3],
    /// `GXDistAttnFn`, used by point and spot lights.
    pub distance_fn: u32,
    pub ref_distance: Curve,
    pub ref_brightness: Curve,
    /// `GXSpotFn` and its cutoff angle, used by spot lights.
    pub spot_fn: u32,
    pub cutoff: Curve,
    /// Present when the light also drives a specular light object.
    pub specular: Option<Scn0Specular>,
}

#[derive(Clone, Debug)]
pub struct Scn0Specular {
    pub index: u32,
    pub color: ColorCurve,
    pub shininess: Curve,
}

#[derive(Clone, Debug)]
pub enum CameraAim {
    /// XYZ angles in degrees.
    Rotate([Curve; 3]),
    LookAt { at: [Curve; 3], twist: Curve },
}

#[derive(Clone, Debug)]
pub struct Scn0Camera {
    pub name: Box<[u8]>,
    pub ref_number: u32,
    pub orthographic: bool,
    pub position: [Curve; 3],
    pub aspect: Curve,
    pub near: Curve,
    pub far: Curve,
    pub aim: CameraAim,
    /// Degrees, for a perspective camera.
    pub fovy: Curve,
    /// For an orthographic camera.
    pub height: Curve,
}

#[derive(Clone, Debug)]
pub struct Scn0 {
    pub name: Box<[u8]>,
    pub frame_count: u16,
    pub looped: bool,
    pub light_sets: Vec<Scn0LightSet>,
    pub ambients: Vec<Scn0Ambient>,
    pub lights: Vec<Scn0Light>,
    pub cameras: Vec<Scn0Camera>,
}

impl<'a> Archive<'a> {
    pub fn scn0_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.scenes.iter().map(|clip| clip.name)
    }

    pub fn load_scn0(&self, name: &[u8]) -> Result<Option<Scn0>, Error> {
        let Some(member) = self.scenes.iter().find(|clip| clip.name == name) else {
            return Ok(None);
        };
        let bytes = member.payload(b"SCN0")?;
        if get(bytes, 8)? != 5 {
            return Err(Error::UnsupportedSceneVersion(get(bytes, 8)?));
        }
        let header = bytes.get(..0x48).ok_or(Error::Malformed)?;
        if word(header, 0x28) != 0 {
            return Err(Error::UnsupportedScene("SCN0 user data"));
        }
        let frame_count = half(header, 0x34);
        let mut scene = Scn0 {
            name: member.name.into(),
            frame_count,
            looped: word(header, 0x38) != 0,
            light_sets: Vec::new(),
            ambients: Vec::new(),
            lights: Vec::new(),
            cameras: Vec::new(),
        };
        let top = Dictionary::parse(bytes, word(header, 0x10) as usize).ok_or(Error::Malformed)?;
        for entry in top.entries() {
            let (group, at) = self.scene_entry(member, &top, entry)?;
            let dir = Dictionary::parse(bytes, at).ok_or(Error::Malformed)?;
            for entry in dir.entries() {
                let (name, at) = self.scene_entry(member, &dir, entry)?;
                // Each record starts with its size.
                let record = bytes
                    .get(at..)
                    .and_then(|tail| tail.get(..get(tail, 0).ok()? as usize))
                    .ok_or(Error::Malformed)?;
                // Curves may point past their record, so they read the clip.
                match group {
                    b"LightSet(NW4R)" => scene
                        .light_sets
                        .push(self.light_set(member, record, at, name)?),
                    b"AmbLights(NW4R)" => {
                        scene.ambients.push(ambient(bytes, at, name, frame_count)?)
                    }
                    b"Lights(NW4R)" => scene.lights.push(light(bytes, at, name, frame_count)?),
                    b"Cameras(NW4R)" => scene.cameras.push(camera(bytes, at, name)?),
                    _ => return Err(Error::UnsupportedScene("SCN0 fog or unknown group")),
                }
            }
        }
        Ok(Some(scene))
    }

    fn scene_entry(
        &self,
        member: &Member<'a>,
        dir: &Dictionary<'_>,
        entry: &[u8; 16],
    ) -> Result<(&'a [u8], usize), Error> {
        let base = dir.span().start;
        let name = self.scene_name(member, base, word(entry, 8))?;
        let at = relative(base, word(entry, 12)).ok_or(Error::Malformed)?;
        Ok((name, at))
    }

    /// A scene's own names can sort ahead of every name in the archive's
    /// directories, so the pool is bounded by the clip's end instead.
    fn scene_name(&self, member: &Member<'a>, base: usize, delta: u32) -> Result<&'a [u8], Error> {
        let end = member.start + member.payload(b"SCN0")?.len();
        let at = relative(member.start + base, delta).ok_or(Error::Malformed)?;
        pooled_name(self.bytes, at, end).map(|(name, _)| name)
    }

    fn light_set(
        &self,
        member: &Member<'a>,
        record: &[u8],
        at: usize,
        name: &[u8],
    ) -> Result<Scn0LightSet, Error> {
        // The ambient name is relative to the record, the light names to the
        // start of their own array.
        let named = |base: usize, field: usize| -> Result<Box<[u8]>, Error> {
            self.scene_name(member, base, get(record, field)?)
                .map(Box::from)
        };
        let ambient = if get(record, 0x14)? == 0 {
            None
        } else {
            Some(named(at, 0x14)?)
        };
        let count = usize::from(get_half(record, 0x1a)? >> 8);
        if count > 8 {
            return Err(Error::Malformed);
        }
        Ok(Scn0LightSet {
            name: name.into(),
            ref_number: get(record, 0x10)?,
            ambient,
            lights: (0..count)
                .map(|i| named(at + 0x1c, 0x1c + i * 4))
                .collect::<Result<_, _>>()?,
        })
    }
}

fn ambient(bytes: &[u8], at: usize, name: &[u8], frames: u16) -> Result<Scn0Ambient, Error> {
    let flags = get(bytes, at + 0x14)?;
    Ok(Scn0Ambient {
        name: name.into(),
        ref_number: get(bytes, at + 0x10)?,
        sets_color: flags & 1 != 0,
        sets_alpha: flags & 2 != 0,
        color: ColorCurve::parse(bytes, at + 0x18, flags & (1 << 31) != 0, frames)?,
    })
}

fn light(bytes: &[u8], at: usize, name: &[u8], frames: u16) -> Result<Scn0Light, Error> {
    let flags = get(bytes, at + 0x1c)?;
    let constant = |bit: u32| flags & (1 << bit) != 0;
    let value = |field: usize, bit: u32| curve(bytes, at + field, constant(bit));
    let color = |field: usize, bit: u32| ColorCurve::parse(bytes, at + field, constant(bit), frames);
    let kind = match flags & 3 {
        0 => LightKind::Point,
        1 => LightKind::Directional,
        2 => LightKind::Spot,
        _ => return Err(Error::UnsupportedScene("SCN0 light type")),
    };
    let enabled = if constant(23) {
        BoolCurve::Constant(flags & (1 << 2) != 0)
    } else {
        let offset = get(bytes, at + 0x20)?;
        let data = relative(at + 0x20, offset).ok_or(Error::Malformed)?;
        BoolCurve::frames(bytes, data, frames)?
    };
    let specular = if flags & (1 << 3) != 0 {
        Some(Scn0Specular {
            index: get(bytes, at + 0x14)?,
            color: color(0x54, 30)?,
            shininess: value(0x58, 31)?,
        })
    } else {
        None
    };
    Ok(Scn0Light {
        name: name.into(),
        ref_number: get(bytes, at + 0x10)?,
        kind,
        enabled,
        sets_color: flags & (1 << 4) != 0,
        sets_alpha: flags & (1 << 5) != 0,
        position: [value(0x24, 19)?, value(0x28, 20)?, value(0x2c, 21)?],
        color: color(0x30, 22)?,
        aim: [value(0x34, 24)?, value(0x38, 25)?, value(0x3c, 26)?],
        distance_fn: get(bytes, at + 0x40)?,
        ref_distance: value(0x44, 28)?,
        ref_brightness: value(0x48, 29)?,
        spot_fn: get(bytes, at + 0x4c)?,
        cutoff: value(0x50, 27)?,
        specular,
    })
}

fn camera(bytes: &[u8], at: usize, name: &[u8]) -> Result<Scn0Camera, Error> {
    let projection = get(bytes, at + 0x14)?;
    let flags = get(bytes, at + 0x18)?;
    let value = |field: usize, bit: u32| curve(bytes, at + field, flags & (1 << bit) != 0);
    if projection > 1 {
        return Err(Error::UnsupportedScene("SCN0 projection"));
    }
    let aim = if flags & 1 == 0 {
        CameraAim::Rotate([value(0x38, 29)?, value(0x3c, 30)?, value(0x40, 31)?])
    } else {
        CameraAim::LookAt {
            at: [value(0x44, 25)?, value(0x48, 26)?, value(0x4c, 27)?],
            twist: value(0x50, 28)?,
        }
    };
    Ok(Scn0Camera {
        name: name.into(),
        ref_number: get(bytes, at + 0x10)?,
        // GXProjectionType: 0 perspective, 1 orthographic.
        orthographic: projection == 1,
        position: [value(0x20, 17)?, value(0x24, 18)?, value(0x28, 19)?],
        aspect: value(0x2c, 20)?,
        near: value(0x30, 21)?,
        far: value(0x34, 22)?,
        aim,
        fovy: value(0x54, 23)?,
        height: value(0x58, 24)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    #[test]
    fn camera_flags_pick_look_at_and_constants() {
        let f = f32::to_bits;
        let mut record = words(&[0x5c, 0, 0, 0, 7, 1, 0xfffe_0003, 0]);
        record.extend(words(&[1.0, 2.0, 3.0, 1.5, 10.0, 100.0].map(f)));
        record.extend(words(&[0.0, 0.0, 0.0, 4.0, 5.0, 6.0, 90.0, 45.0, 448.0].map(f)));
        let camera = camera(&record, 0, b"camera0").unwrap();
        assert!(camera.orthographic);
        assert_eq!(camera.ref_number, 7);
        assert_eq!(camera.height, Curve::Constant(448.0));
        let CameraAim::LookAt { at, twist } = camera.aim else {
            panic!("rotate");
        };
        assert_eq!(at, [4.0, 5.0, 6.0].map(Curve::Constant));
        assert_eq!(twist, Curve::Constant(90.0));
    }

    #[test]
    fn light_keys_are_found_from_the_field() {
        // Point light, enabled, everything constant except X (bit 19).
        let flags = 4 | (0xfff8_0000 & !(1 << 19));
        let mut fields = vec![0u32; 23];
        fields[0] = 0x5c;
        fields[7] = flags;
        fields[9] = 0x5c - 0x24;
        fields.extend([1 << 16, 0, 0f32.to_bits(), 8f32.to_bits(), 0]);
        let light = light(&words(&fields), 0, b"main", 1).unwrap();
        assert_eq!(light.kind, LightKind::Point);
        assert_eq!(light.enabled, BoolCurve::Constant(true));
        assert_eq!(light.position[0].sample(0.0), 8.0);
        assert!(light.specular.is_none());
    }
}
