fn be16(bytes: &mut [u8], index: usize, value: u16) {
    bytes[index..index + 2].copy_from_slice(&value.to_be_bytes());
}

pub fn stage_bytes() -> Vec<u8> {
    let mut blocks: [Vec<u8>; 14] = std::array::from_fn(|_| Vec::new());
    blocks[0] = vec![0; 128];
    blocks[0][..7].copy_from_slice(b"fixture");
    blocks[1] = vec![0; 20];
    blocks[1][16] = 1;
    blocks[6] = vec![0; 3 * 20];
    for (id, e) in blocks[6].as_chunks_mut::<20>().0.iter_mut().enumerate() {
        be16(e, 0, [4, 8, 10][id]);
        be16(e, 2, 2);
        e[8] = (id + 1) as u8;
        e[10] = u8::MAX;
        e[13] = if id == 0 { 1 } else { 2 };
        if id == 2 {
            e[9] = 2;
        }
    }
    blocks[7] = vec![0; 32];
    for (i, object) in blocks[7].as_chunks_mut::<16>().0.iter_mut().enumerate() {
        be16(object, 0, 7 + i as u16);
        be16(object, 2, 5 + i as u16);
        be16(object, 4, 3);
        object[12] = (i + 1) as u8;
    }
    blocks[7].extend([255; 4]);
    blocks[9] = vec![0; 48];
    for (i, area) in blocks[9].as_chunks_mut::<24>().0.iter_mut().enumerate() {
        be16(area, 4, 480);
        be16(area, 6, 256);
        area[12] = (i + 1) as u8;
    }
    let mut bytes = vec![0; 14 * 8];
    for (i, block) in blocks.into_iter().enumerate() {
        let offset = bytes.len() as u32;
        bytes[i * 8..i * 8 + 4].copy_from_slice(&offset.to_be_bytes());
        bytes[i * 8 + 4..i * 8 + 8].copy_from_slice(&(block.len() as u32).to_be_bytes());
        bytes.extend(block);
    }
    bytes
}

pub fn placements(entries: &[[u16; 5]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &entry in entries {
        bytes.extend(entry.into_iter().flat_map(u16::to_be_bytes));
    }
    bytes.extend([255; 2]);
    bytes
}

pub type Directory<'a> = (&'a str, &'a [(&'a str, Vec<u8>)]);

pub fn pack(dirs: &[Directory<'_>]) -> Vec<u8> {
    let mut names = vec![0];
    let mut add_name = |name: &str| {
        let at = names.len() as u32;
        names.extend_from_slice(name.as_bytes());
        names.push(0);
        at
    };
    let count = 1 + dirs
        .iter()
        .map(|(_, files)| 1 + files.len() as u32)
        .sum::<u32>();
    let mut nodes = vec![[1 << 24, 0, count]];
    let mut data = Vec::new();
    for &(dir, files) in dirs {
        nodes.push([
            1 << 24 | add_name(dir),
            0,
            nodes.len() as u32 + 1 + files.len() as u32,
        ]);
        for (name, bytes) in files {
            nodes.push([add_name(name), data.len() as u32, bytes.len() as u32]);
            data.extend_from_slice(bytes);
            data.resize(data.len().next_multiple_of(32), 0);
        }
    }
    let size = 12 * count + names.len() as u32;
    let data_start = (32 + size).next_multiple_of(32);
    let mut bytes = Vec::new();
    for word in [0x55aa_382d, 32, size, data_start, 0, 0, 0, 0] {
        bytes.extend_from_slice(&word.to_be_bytes());
    }
    for [kind, offset, size] in nodes {
        let offset = if kind >> 24 == 0 {
            offset + data_start
        } else {
            offset
        };
        for word in [kind, offset, size] {
            bytes.extend_from_slice(&word.to_be_bytes());
        }
    }
    bytes.extend(names);
    bytes.resize(data_start as usize, 0);
    bytes.extend(data);
    bytes
}

pub fn wide_stage_bytes(origin: (u16, u16)) -> Vec<u8> {
    let mut bytes = stage_bytes();
    let block = |bytes: &[u8], index: usize| {
        let i = index * 8;
        u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap()) as usize
    };
    let entrances = block(&bytes, 6);
    let objects = block(&bytes, 7);
    let areas = block(&bytes, 9);
    for (index, relative_x) in [4, 166, 170].into_iter().enumerate() {
        be16(&mut bytes, entrances + index * 20, origin.0 + relative_x);
        be16(&mut bytes, entrances + index * 20 + 2, origin.1 + 2);
    }
    for (index, relative_x) in [6, 169].into_iter().enumerate() {
        be16(&mut bytes, objects + index * 16 + 2, origin.0 + relative_x);
        be16(&mut bytes, objects + index * 16 + 4, origin.1 + 4);
    }
    for (index, relative_x) in [0, 160].into_iter().enumerate() {
        let area = areas + index * 24;
        be16(&mut bytes, area, (origin.0 + relative_x) * 16);
        be16(&mut bytes, area + 2, origin.1 * 16);
        be16(&mut bytes, area + 4, 160 * 16);
        be16(&mut bytes, area + 6, 48 * 16);
    }
    bytes
}
