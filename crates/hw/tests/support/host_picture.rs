pub fn rlyt_sections<const N: usize>(sections: [(&[u8; 4], Vec<u8>); N]) -> Vec<u8> {
    let mut rlyt = b"RLYT\xfe\xff\0\x08".to_vec();
    let size = 16
        + sections
            .iter()
            .map(|(_, section)| 8 + section.len())
            .sum::<usize>();
    rlyt.extend((size as u32).to_be_bytes());
    rlyt.extend(16u16.to_be_bytes());
    rlyt.extend((sections.len() as u16).to_be_bytes());
    for (tag, body) in sections {
        rlyt.extend(tag);
        rlyt.extend(((8 + body.len()) as u32).to_be_bytes());
        rlyt.extend(body);
    }
    rlyt
}

pub fn modulate_picture_sections(wrap_s: u8) -> [Vec<u8>; 3] {
    let mut canvas = vec![0; 4];
    canvas.extend(640.0f32.to_be_bytes());
    canvas.extend(528.0f32.to_be_bytes());
    let mut textures = b"\0\x01\0\0\0\0\0\x08\0\0\0\0".to_vec();
    textures.extend(b"ink-\xff.tpl\0");
    let mut material = vec![0; 72];
    material[1] = 1;
    material[4..8].copy_from_slice(&16u32.to_be_bytes());
    material[68..72].copy_from_slice(&0x0384_1101u32.to_be_bytes());
    material.extend([0, 0, 0x1c | wrap_s, 4]); // name slot, nearest filters, wrap
    material.extend([1, 4, 60, 0, 1, 1, 0, 0, 0xe4, 0, 0, 0]); // texgen, channel, swap
    material.extend([0, 4, 0, 0, 0x8f, 0xfa, 0, 1, 0x47, 0x75, 0, 1, 0, 0, 0, 0]);
    material.extend([0x77, 0, 0, 0, 1, 4, 5, 15]); // alpha compare and blend
    [canvas, textures, material]
}

pub fn picture_archive(layout: &[u8], tpl: &[u8]) -> Vec<u8> {
    let names = b"\0spare\0timg\0ink-\xff.tpl\0plate.brlyt\0pack\0blyt\0";
    let header = 10 * 12 + names.len();
    let data = (32 + header).next_multiple_of(32);
    let layout_at = data + 32;
    let tex_at = (layout_at + layout.len()).next_multiple_of(32);
    let nodes = [
        [0x0100_0000, 0, 10], // root
        [0x0100_0001, 0, 5],  // spare
        [0x0100_0007, 1, 4],  // spare/timg
        [12, data as u32, 1], // same texture name, bad payload
        [22, data as u32, 1], // same layout name, bad payload
        [0x0100_0022, 0, 10], // pack
        [0x0100_0027, 5, 8],  // pack/blyt
        [22, layout_at as u32, layout.len() as u32],
        [0x0100_0007, 5, 10], // pack/timg
        [12, tex_at as u32, tpl.len() as u32],
    ];
    let mut bytes = vec![0; tex_at + tpl.len()];
    let header_words = [0x55aa_382du32, 32, header as u32, data as u32];
    for (chunk, word) in bytes[..16]
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(header_words)
    {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    for (chunk, word) in bytes[32..152]
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(nodes.into_iter().flatten())
    {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    bytes[152..152 + names.len()].copy_from_slice(names);
    bytes[layout_at..layout_at + layout.len()].copy_from_slice(layout);
    bytes[tex_at..].copy_from_slice(tpl);
    bytes
}

pub fn solid_picture_archive() -> Vec<u8> {
    let [canvas, textures, material] = modulate_picture_sections(0);
    let mut picture = vec![0; 28];
    picture[..3].copy_from_slice(&[1, 0, 255]);
    for value in [64.0f32, -64.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 32.0, 32.0] {
        picture.extend(value.to_be_bytes());
    }
    picture.extend([255; 16]);
    picture.extend([0, 0, 1, 0]);
    for value in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0] {
        picture.extend(value.to_be_bytes());
    }
    let rlyt = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", textures),
        (b"mat1", material),
        (b"pic1", picture),
    ]);

    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend([0x07, 0xe0].repeat(64)); // opaque green RGB565
    picture_archive(&rlyt, &tpl)
}

pub fn solid_picture_triangles(direct_st: bool) -> Vec<u8> {
    let mut bytes = vec![0x90, 0, 6];
    let corners = [(64.0f32, 64.0f32), (96.0, 64.0), (96.0, 96.0), (64.0, 96.0)];
    let texcoords = [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    for index in [0, 1, 2, 0, 2, 3] {
        let (x, y) = corners[index];
        for value in [x, y, 0.375] {
            bytes.extend(value.to_be_bytes());
        }
        bytes.extend([255; 4]);
        if direct_st {
            let (s, t) = texcoords[index];
            bytes.extend(s.to_be_bytes());
            bytes.extend(t.to_be_bytes());
        }
    }
    bytes
}
