use std::io::{self, Write};

pub(super) fn write(
    mut output: impl Write,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> io::Result<()> {
    output.write_all(b"\x89PNG\r\n\x1a\n")?;
    let mut header = [0; 13];
    header[..4].copy_from_slice(&width.to_be_bytes());
    header[4..8].copy_from_slice(&height.to_be_bytes());
    header[8..10].copy_from_slice(&[8, 6]);
    chunk(&mut output, b"IHDR", &header)?;

    let mut scanlines = Vec::with_capacity(rgba.len() + height as usize);
    for row in rgba.chunks_exact(width as usize * 4) {
        scanlines.push(0); // PNG filter type None.
        scanlines.extend_from_slice(row);
    }

    let mut zlib = Vec::with_capacity(scanlines.len() + scanlines.len().div_ceil(65_535) * 5 + 6);
    zlib.extend_from_slice(&[0x78, 0x01]);
    let mut blocks = scanlines.chunks(65_535).peekable();
    while let Some(block) = blocks.next() {
        zlib.push(u8::from(blocks.peek().is_none()));
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &scanlines {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
    chunk(&mut output, b"IDAT", &zlib)?;
    chunk(&mut output, b"IEND", &[])
}

fn chunk(output: &mut impl Write, kind: &[u8; 4], bytes: &[u8]) -> io::Result<()> {
    output.write_all(&(bytes.len() as u32).to_be_bytes())?;
    output.write_all(kind)?;
    output.write_all(bytes)?;
    let mut crc = u32::MAX;
    for &byte in kind.iter().chain(bytes) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    output.write_all(&(!crc).to_be_bytes())
}
