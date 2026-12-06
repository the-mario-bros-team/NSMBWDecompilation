pub fn words(bytes: &mut [u8], at: usize, values: &[u32]) {
    for (i, value) in values.iter().enumerate() {
        bytes[at + i * 4..at + i * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
}

fn dictionary(bytes: &mut [u8], at: usize, records: &[(usize, usize)]) {
    words(
        bytes,
        at,
        &[
            24 + 16 * records.len() as u32,
            records.len() as u32,
            0xffff_0000,
            0,
        ],
    );
    for (i, &(name, target)) in records.iter().enumerate() {
        words(
            bytes,
            at + 32 + i * 16,
            &[
                if name == 0 { 0 } else { (name - at) as u32 },
                (target - at) as u32,
            ],
        );
    }
}

fn pooled(bytes: &mut Vec<u8>, name: &[u8]) -> usize {
    let offset = bytes.len() + 4;
    bytes.extend((name.len() as u32).to_be_bytes());
    bytes.extend_from_slice(name);
    bytes.push(0);
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    offset
}

pub fn model_archive() -> Vec<u8> {
    const MODEL: usize = 0xc0;
    const LEN: usize = 0xa40;
    const TEX: usize = MODEL + LEN;
    let mut bytes = vec![0; TEX + 0x60];
    let models = pooled(&mut bytes, b"3DModels(NW4R)");
    let textures = pooled(&mut bytes, b"Textures(NW4R)");
    let name = pooled(&mut bytes, b"board");
    let material = pooled(&mut bytes, b"paint");
    let texture = pooled(&mut bytes, b"grain");
    let draw_opa = pooled(&mut bytes, b"DrawOpa");
    let bone = pooled(&mut bytes, b"root");
    let size = bytes.len() as u32;
    words(
        &mut bytes,
        0,
        &[
            0x6272_6573,
            0xfeff_0000,
            size,
            0x0010_0003,
            0x726f_6f74,
            0x90,
        ],
    );
    dictionary(&mut bytes, 0x18, &[(models, 0x50), (textures, 0x78)]);
    dictionary(&mut bytes, 0x50, &[(name, MODEL)]);
    dictionary(&mut bytes, 0x78, &[(texture, TEX)]);
    words(
        &mut bytes,
        TEX,
        &[
            0x5445_5830,
            0x60,
            3,
            (-(TEX as i32)) as u32,
            0x40,
            (texture - TEX) as u32,
            0,
            0x0008_0004,
            gx::texture::I8,
            1,
        ],
    );
    bytes[TEX + 0x40..TEX + 0x60].fill(0x89);
    let mdl = &mut bytes[MODEL..MODEL + LEN];
    words(
        mdl,
        0,
        &[
            0x4d44_4c30,
            LEN as u32,
            11,
            (-(MODEL as i32)) as u32,
            0x900,
            0x928,
            0xa0,
        ],
    );
    words(mdl, 0x24, &[0x240]);
    words(mdl, 0x30, &[0x2e0, 0, 0xc8]);
    words(mdl, 0x48, &[(name - MODEL) as u32, 0x40]);
    words(mdl, 0x5c, &[3, 1]);
    words(mdl, 0x68, &[1]);
    words(mdl, 0x70, &[0x40]);
    words(mdl, 0x8c, &[1, 0]);
    for (group, record) in [(0xa0, 0x100), (0xc8, 0x180), (0x240, 0x280)] {
        dictionary(mdl, group, &[(0, record)]);
    }
    words(
        mdl,
        0x100,
        &[0x64, 0xffff_ff00, 0x40, 0, 0, 1, 4, 0x000c_0003],
    );
    words(
        mdl,
        0x140,
        &[-0.5_f32, -0.5, 0.25, 0.5, -0.5, 0.5, 0.0, 0.5, 0.75].map(f32::to_bits),
    );
    let object = &mut mdl[0x180..0x240];
    words(object, 0, &[0xc0, 0xffff_fe80, 0, 0x400, 2, 0x10]);
    words(object, 0x18, &[0x30, 27, 0x58, 0x10, 9, 0x8c, 0x2200]);
    words(object, 0x40, &[3, 1]);
    object[0x4a..0x64].fill(0xff);
    object[0x50..0x52].fill(0);
    words(object, 0x64, &[0x68]);
    object[0x70..0x8b].copy_from_slice(&[
        8, 0x50, 0, 0, 4, 0, 8, 0x60, 0, 0, 0, 2, 8, 0x70, 1, 0x20, 0, 9, 0x10, 0, 0, 0x10, 8, 0,
        0, 0, 0x10,
    ]);
    object[0xb0..0xb9].copy_from_slice(&[0x90, 0, 3, 0, 0, 1, 1, 2, 2]);
    words(
        mdl,
        0x280,
        &[0x58, 0xffff_fd80, 0x40, 0, 0, 1, 4, 0x0008_0003],
    );
    words(
        mdl,
        0x2c0,
        &[0.0_f32, 0.0, 1.0, 0.0, 0.0, 1.0].map(f32::to_bits),
    );
    dictionary(mdl, 0x2e0, &[(material - MODEL, 0x320)]);
    words(
        mdl,
        0x320,
        &[0x5e0, 0xffff_fce0, (material - MODEL - 0x320) as u32, 0],
    );
    words(mdl, 0x34c, &[1, 0x418, 0, 0, 0x460]);
    words(mdl, 0x738, &[(texture - MODEL - 0x738) as u32]);
    dictionary(mdl, 0x900, &[(draw_opa - MODEL, 0x950)]);
    dictionary(mdl, 0x928, &[(bone - MODEL, 0x970)]);
    mdl[0x950..0x959].copy_from_slice(&[4, 0, 0, 0, 0, 0, 0, 0, 1]);
    words(
        mdl,
        0x970,
        &[
            0xd0,
            0xffff_f690,
            (bone - MODEL - 0x970) as u32,
            0,
            0,
            0x100,
        ],
    );
    bytes
}
