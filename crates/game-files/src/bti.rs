//! `.bti` textures: a 0x20-byte header and one GX image. Only the header
//! fields that the files' sizes and images bear out are named.

use crate::{array, be16, be32, Error};

const HEADER_SIZE: usize = 0x20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bti {
    /// A GX texture format, as `gx::texture` numbers them.
    pub format: u8,
    pub unk_1: u8,
    pub width: u16,
    pub height: u16,
    /// Offsets 6 to 0x1C.
    pub unk_6: [u8; 0x16],
    /// The image and whatever follows it.
    pub data: Vec<u8>,
}

impl Bti {
    pub fn parse(file: &[u8]) -> Result<Self, Error> {
        if file.len() < HEADER_SIZE {
            return Err(Error("shorter than a texture header".into()));
        }
        let (format, width, height) = (file[0], be16(file, 2), be16(file, 4));
        use gx::texture::*;
        let direct = [I4, I8, IA4, IA8, RGB565, RGB5A3, RGBA8, CMPR].contains(&u32::from(format));
        if !direct {
            return Err(Error(format!("texture format {format} is not read")));
        }
        let size = level_size(u32::from(format), width.into(), height.into());
        let data = file
            .get(be32(file, 0x1c) as usize..)
            .filter(|d| d.len() >= size)
            .ok_or_else(|| Error("image runs past the end".into()))?;
        Ok(Self {
            format,
            unk_1: file[1],
            width,
            height,
            unk_6: array(file, 6),
            data: data.to_vec(),
        })
    }

    /// Bytes of the image itself.
    pub fn image_size(&self) -> usize {
        gx::texture::level_size(self.format.into(), self.width.into(), self.height.into())
    }

    /// The image as RGBA8, `width * height * 4` bytes.
    pub fn rgba(&self) -> Vec<u8> {
        gx::texture::decode(
            self.format.into(),
            self.width.into(),
            self.height.into(),
            &self.data,
            &[],
            0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_and_image() {
        // 4x4 RGB5A3, all opaque white.
        let mut file = vec![0; HEADER_SIZE];
        file[..6].copy_from_slice(&[5, 0, 0, 4, 0, 4]);
        file[0x1f] = HEADER_SIZE as u8;
        file.extend([0xff; 32]);
        let bti = Bti::parse(&file).unwrap();
        assert_eq!((bti.width, bti.height, bti.image_size()), (4, 4, 32));
        assert_eq!(bti.rgba(), [255; 64]);
        for end in 0..file.len() {
            assert!(Bti::parse(&file[..end]).is_err(), "cut at {end}");
        }
        file[0] = 9;
        assert!(Bti::parse(&file).is_err());
    }
}
