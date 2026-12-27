//! Compares a layout drawn by `gx::host_rlyt` with the game's own drawing of
//! it in a GX capture ([`gx::capture`], taken in a `--headless` run). Offscreen.
//!
//!   layout_compare <capture> [--field <n>] [--quads <first>:<count>,...] [--out <prefix>]
//!       lists the field's quads and saves them as <prefix>-game.png
//!   ... --arc <file.arc> --layout <member> [--clip <member>@<frame>[@<group>]]...
//!       [--adjust <x scale>] [--borrow]
//!       also draws the layout, without its text, over the same canvas, prints
//!       how far corners, texture coordinates, colors, state and pixels are
//!       apart, and saves <prefix>-host.png and <prefix>-diff.png (differences
//!       eight times as bright)
//!
//!   ... --scan <file.arc> [--adjust <x scale>]
//!       tries every layout of the archive, without text, against the field's
//!       quads (in order, other quads skipped): with the clips the capture's RAM
//!       shows running, at their frames (each on its group, and on the whole layout),
//!       then with no clip, then with each clip alone at each frame. Prints "EXACT"
//!       for a layout whose quads all match and whose pixels are equal (images
//!       the game replaces while it runs are borrowed from it, and counted), else
//!       the best partial match. Only the first field's RAM is read: use `--field 0`.
//!
//! `--quads` picks the layout's quads out of the field: leave out its text and
//! whatever else is on screen. The game keeps a clip's frame in its
//! `AnimTransform` (offset 0x10), which the capture's RAM has. `--adjust` is the
//! location adjustment, by default the one of a 16:9 screen (608/832).
//! `--borrow` is for a layout with placeholder images that the game replaces
//! while it runs: a host quad whose image has another size than the game's gets
//! the game's image, so such a quad proves nothing about its own image.
//! Captures and pictures hold game data: keep them out of git.

use guest_mem::{Mem, NullMmio};
use gx::capture::{Capture, Rec};
use gx::host_rlyt::{AnimationFrame, GroupClip, LivePane, PictureAnimation};
use gx::thread::GpuPort;
use gx::{sh, u8_archive, Cmd, Draw, Gpu, Output, Rect};
use render::{EfbSnapshot, Options};
use std::path::Path;

const EFB: [f32; 2] = [640.0, 528.0];
/// Layout units across and down: every layout here has this canvas.
const CANVAS: [f32; 2] = [608.0, 456.0];

#[derive(Clone, Copy, Default)]
struct Corner {
    /// In EFB pixels.
    pos: [f32; 2],
    tex: [[f32; 2]; 8],
    color: [f32; 4],
}

/// Corners sorted by position, clipped to the scissor.
struct Quad {
    corners: Vec<Corner>,
    draw: Draw,
}

/// Makes every quad a draw of its own: the decoder joins draws of one state.
fn split(out: &mut Output) {
    let cmds = std::mem::take(&mut out.cmds);
    for cmd in cmds {
        if let Cmd::Draw(draw) = cmd {
            out.cmds.extend((0..draw.count / 6).map(|i| {
                Cmd::Draw(Draw {
                    first: draw.first + i * 6,
                    count: 6,
                    ..draw
                })
            }));
        }
    }
}

fn draws(out: &Output) -> impl Iterator<Item = Draw> + '_ {
    out.cmds.iter().filter_map(|cmd| match cmd {
        Cmd::Draw(draw) => Some(*draw),
        _ => None,
    })
}

fn quad(out: &Output, draw: Draw) -> Quad {
    let mut used = out.indices[draw.first as usize..][..draw.count as usize].to_vec();
    used.sort_unstable();
    used.dedup();
    let corners = used.iter().map(|&index| {
        let v = &out.vertices[index as usize];
        let [x, y] = [v.pos[0] / v.pos[3], v.pos[1] / v.pos[3]];
        Corner {
            pos: [(x + 1.0) * 0.5 * EFB[0], (1.0 - y) * 0.5 * EFB[1]],
            tex: v.tex.map(|t| [t[0], t[1]]),
            color: v.color[0],
        }
    });
    let mut corners: Vec<_> = corners.collect();
    clip(&mut corners, draw.scissor);
    corners.sort_by_key(|c| c.pos.map(|v| (v * 16.0).round() as i32));
    Quad { corners, draw }
}

/// Cuts a polygon at the scissor's edges. Empty if nothing is left.
fn clip(corners: &mut Vec<Corner>, scissor: Rect) {
    let low = [scissor.x, scissor.y].map(|v| v as f32);
    let high = [scissor.x + scissor.w, scissor.y + scissor.h].map(|v| v as f32);
    for axis in 0..2 {
        for (edge, sign) in [(low[axis], 1.0), (high[axis], -1.0)] {
            let inside = |c: &Corner| (c.pos[axis] - edge) * sign;
            let mut kept = Vec::new();
            for (i, a) in corners.iter().enumerate() {
                let b = &corners[(i + 1) % corners.len()];
                let (da, db) = (inside(a), inside(b));
                if da >= 0.0 {
                    kept.push(*a);
                }
                if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                    let t = da / (da - db);
                    let mix = |a: f32, b: f32| a + (b - a) * t;
                    let mut cut = Corner {
                        pos: std::array::from_fn(|n| mix(a.pos[n], b.pos[n])),
                        color: std::array::from_fn(|n| mix(a.color[n], b.color[n])),
                        tex: std::array::from_fn(|m| {
                            std::array::from_fn(|n| mix(a.tex[m][n], b.tex[m][n]))
                        }),
                    };
                    cut.pos[axis] = edge;
                    kept.push(cut);
                }
            }
            *corners = kept;
        }
    }
}

/// The captured field's output, from guest registers and RAM.
fn game_field(path: &str, field: usize) -> Output {
    let bytes = std::fs::read(path).expect("reading the capture");
    let cap = Capture::parse(&bytes).expect("parsing the capture");
    let mut mem = Mem::new(Box::new(NullMmio));
    for (base, ram) in [(0x8000_0000, &cap.mem1), (0x9000_0000, &cap.mem2)] {
        if let Some(at) = mem.ram_mut(base, ram.len()) {
            at.copy_from_slice(ram);
        }
    }
    let mut gpu = Gpu::default();
    gpu.snap_regs(&mut guest_mem::snap::Snap::loader(cap.regs.clone()));
    let mut out = Output::default();
    let mut textures = Vec::new();
    for recs in &cap.fields[..=field] {
        // The switch counts from the next field on.
        gpu.records_next = true;
        out = gpu.take_output();
        textures.append(&mut out.new_textures);
        for rec in recs {
            match rec {
                Rec::Data(data) => gpu.feed(data, &mem.view(), &mut Vec::new()),
                Rec::World(camera) => gpu.set_world(*camera),
            }
        }
    }
    let mut last = gpu.take_output();
    textures.append(&mut last.new_textures);
    drop(out);
    last.new_textures = textures;
    last
}

fn renderer() -> vk_render::Renderer {
    vk_render::Renderer::headless(Options {
        scale: 1.0,
        ..Options::default()
    })
    .expect("a Vulkan device")
}

fn render_on(r: &mut vk_render::Renderer, out: &Output) -> EfbSnapshot {
    r.render(out, &out.vertices, true, 0, 0, 0).unwrap();
    r.efb_snapshot().unwrap()
}

fn render(out: &Output) -> EfbSnapshot {
    render_on(&mut renderer(), out)
}

fn save(path: &str, rgba: &[u8]) {
    let opaque: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2], 255])
        .collect();
    render::save_png(Path::new(path), 640, 528, &opaque).unwrap();
}

/// Largest distances: corners in pixels, coordinates, and colors of 255.
fn distance(a: &Quad, b: &Quad, texgens: usize) -> Option<[f32; 3]> {
    if a.corners.len() != b.corners.len() {
        return None;
    }
    let mut worst = [0f32; 3];
    for (a, b) in a.corners.iter().zip(&b.corners) {
        let far = |a: &[f32], b: &[f32]| {
            let far = a.iter().zip(b).map(|(a, b)| (a - b).abs());
            far.fold(0f32, f32::max)
        };
        let tex = [a, b].map(|c| c.tex[..texgens].as_flattened());
        let found = [
            far(&a.pos, &b.pos),
            far(tex[0], tex[1]),
            far(&a.color, &b.color) * 255.0,
        ];
        for (worst, found) in worst.iter_mut().zip(found) {
            *worst = worst.max(found);
        }
    }
    Some(worst)
}

/// Words that can change a pixel: the shared stages, used coordinates, and
/// indirect textures, fog and Z texture only if on. A stage more on one side
/// shows in `GENMODE`.
fn state(words: &[u32], stages: usize) -> Vec<u32> {
    let mut words = words.to_vec();
    let mode = words[sh::GENMODE];
    let clear = |words: &mut [u32], range: std::ops::Range<usize>| words[range].fill(0);
    for stage in stages..16 {
        clear(&mut words, sh::ENV + stage * 2..sh::ENV + stage * 2 + 2);
        clear(&mut words, sh::IND_CMD + stage..sh::IND_CMD + stage + 1);
        // Two stages to a word. A KSEL word also has a swap table row.
        let half = stage % 2 * 12;
        words[sh::TREF + stage / 2] &= !(0xfff << half);
        words[sh::KSEL + stage / 2] &= !(0x3ff << (4 + stage % 2 * 10));
    }
    for ksel in &mut words[sh::KSEL..sh::KSEL + 8] {
        *ksel &= 0xff_ffff;
    }
    // PREV: stage 0 reading it would show in the pixels.
    clear(&mut words, sh::TEV_COLOR..sh::TEV_COLOR + 2);
    clear(
        &mut words,
        sh::SU_SIZE + (mode & 15) as usize..sh::SU_SIZE + 8,
    );
    if mode >> 16 & 7 == 0 {
        clear(&mut words, sh::IND_CMD..sh::IND_MTX + 9);
    }
    if words[sh::FOG + 3] >> 21 & 7 == 0 {
        clear(&mut words, sh::FOG..sh::ZTEX);
    }
    if words[sh::ZTEX + 1] >> 2 & 3 == 0 {
        clear(&mut words, sh::ZTEX..sh::ZTEX + 2);
    }
    // When depth is tested, not what is drawn.
    words[sh::PE_CONTROL] &= !(1 << 6);
    for sampler in &mut words[sh::SAMPLER..sh::SAMPLER + 8] {
        if *sampler >> 5 & 3 == 0 {
            *sampler &= !(1 << 8); // Level of detail without mipmaps.
        }
    }
    // Texture IDs are each decoder's own.
    clear(&mut words, sh::TEX..sh::TEX + 8);
    words
}

/// Gives the host quads the game's images where the sizes differ.
fn borrow(host: &mut Output, game: &Output, pairs: &[(Draw, Draw)]) -> usize {
    const APART: u32 = 1 << 30;
    let mut borrowed = 0;
    for (theirs, ours) in pairs {
        let from = &game.shadings[theirs.shading as usize].0;
        let mut shading = host.shadings[ours.shading as usize];
        if from[sh::TEX_SIZE] == shading.0[sh::TEX_SIZE] {
            continue;
        }
        borrowed += 1;
        shading.0[sh::TEX] = from[sh::TEX] + APART;
        for word in [sh::TEX_SIZE, sh::SU_SIZE] {
            shading.0[word] = from[word];
        }
        for cmd in &mut host.cmds {
            if let Cmd::Draw(draw) = cmd {
                if draw.first == ours.first {
                    draw.shading = host.shadings.len() as u32;
                }
            }
        }
        host.shadings.push(shading);
    }
    let images = game.new_textures.iter().cloned();
    host.new_textures.extend(images.map(|mut image| {
        image.id += APART;
        image
    }));
    println!("{borrowed} quads borrow the game's image");
    borrowed
}

fn describe(out: &Output, draw: Draw) -> String {
    let quad = quad(out, draw);
    let words = &out.shadings[draw.shading as usize].0;
    let maps: Vec<_> = (0..8)
        .filter(|&map| words[sh::TEX + map] != gx::NO_TEXTURE)
        .map(|map| words[sh::TEX_SIZE + map])
        .map(|size| format!("{}x{}", size & 0xffff, size >> 16))
        .collect();
    let [first, last] = [quad.corners.first(), quad.corners.last()].map(|c| c.map(|c| c.pos));
    let color = quad
        .corners
        .first()
        .map(|c| c.color.map(|v| (v * 255.0).round()));
    format!(
        "{first:.1?} to {last:.1?} maps {maps:?} stages {} color {color:?} {:?}",
        (words[sh::GENMODE] >> 10 & 15) + 1,
        draw.raster
    )
}

/// Where the game's projection and viewport put the layout canvas.
fn canvas(out: &Output, draw: Draw) -> Rect {
    let area = canvas_at(out, draw).expect("a canvas on whole pixels");
    println!("projection and viewport put the canvas at {area:?}");
    area
}

/// [canvas], or none if the draw is not on a layout canvas.
fn canvas_at(out: &Output, draw: Draw) -> Option<Rect> {
    let vertex = out.indices[draw.first as usize];
    let record = out
        .records
        .iter()
        .find(|r| (r.first..r.first + r.count).contains(&vertex))?;
    let (p, v) = (record.projection, record.viewport);
    let x = |x: f32| (x * p[0] + p[1]) * v[0] + v[3] - 342.0;
    let y = |y: f32| (y * p[2] + p[3]) * v[1] + v[4] - 342.0;
    let [w, h] = CANVAS.map(|v| v / 2.0);
    let edges = [x(-w), y(h), x(w), y(-h)];
    if edges
        .iter()
        .any(|v| !((v - v.round()).abs() < 0.01 && *v >= 0.0))
    {
        return None;
    }
    let [left, top, right, bottom] = edges.map(|v| v.round() as u32);
    (right > left && bottom > top).then_some(Rect {
        x: left,
        y: top,
        w: right - left,
        h: bottom - top,
    })
}

/// The capture's first field's RAM (MEM1 then MEM2) with its base addresses.
fn capture_ram(path: &str) -> Vec<(u32, Vec<u8>)> {
    let bytes = std::fs::read(path).expect("reading the capture");
    let cap = Capture::parse(&bytes).expect("parsing the capture");
    vec![(0x8000_0000, cap.mem1), (0x9000_0000, cap.mem2)]
}

/// Clips the game has running. Each clip file is loaded in RAM (found by its
/// first 32 bytes) and wrapped in a resource object `[vtable, file, X, pai1
/// block]`, where `pai1` is the file's address plus 0x10. Every `AnimTransform`
/// that plays the clip holds `X` at offset 0xC and its frame at 0x10. Returns
/// the frames of the running instances, for each clip of `heads`.
fn running_clips(ram: &[(u32, Vec<u8>)], heads: &[[u8; 32]]) -> Vec<(usize, f32)> {
    use std::collections::{HashMap, HashSet};
    let word = |data: &[u8], at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
    let by_head: HashMap<&[u8; 32], usize> =
        heads.iter().enumerate().map(|(i, h)| (h, i)).collect();
    let mut by_pai: HashMap<u32, usize> = HashMap::new();
    for (base, data) in ram {
        for at in (0..data.len().saturating_sub(32)).step_by(4) {
            if &data[at..at + 4] != b"RLAN" {
                continue;
            }
            if let Some(&clip) = by_head.get(<&[u8; 32]>::try_from(&data[at..at + 32]).unwrap()) {
                by_pai.insert(base + at as u32 + 0x10, clip);
            }
        }
    }
    let mut by_x: HashMap<u32, usize> = HashMap::new();
    let mut resources: HashSet<(u32, usize)> = HashSet::new();
    for (base, data) in ram {
        for at in (4..data.len().saturating_sub(4)).step_by(4) {
            if let Some(&clip) = by_pai.get(&word(data, at)) {
                by_x.insert(word(data, at - 4), clip);
                resources.insert((*base, at - 4));
            }
        }
    }
    let mut found = Vec::new();
    for (base, data) in ram {
        for at in (0..data.len().saturating_sub(8)).step_by(4) {
            let Some(&clip) = by_x.get(&word(data, at)) else {
                continue;
            };
            if resources.contains(&(*base, at)) {
                continue;
            }
            let frame = f32::from_bits(word(data, at + 4));
            let sane = frame.is_finite() && (0.0..=10_000.0).contains(&frame);
            if sane && !found.contains(&(clip, frame)) {
                found.push((clip, frame));
            }
        }
    }
    found
}

/// The names of a layout's pane groups, from its `grp1` blocks.
fn group_names(brlyt: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = 0x10;
    while at + 8 <= brlyt.len() {
        let size = u32::from_be_bytes(brlyt[at + 4..at + 8].try_into().unwrap()) as usize;
        if &brlyt[at..at + 4] == b"grp1" && at + 24 <= brlyt.len() {
            let name = &brlyt[at + 8..at + 24];
            let end = name.iter().position(|&b| b == 0).unwrap_or(16);
            names.push(String::from_utf8_lossy(&name[..end]).into_owned());
        }
        if size < 8 {
            break;
        }
        at += size;
    }
    names
}

/// The names of a layout's panes, from its `pan1`, `pic1`, `txt1`, `wnd1` and
/// `bnd1` blocks, in file order.
fn pane_names(brlyt: &[u8]) -> Vec<Vec<u8>> {
    let mut names = Vec::new();
    let mut at = 0x10;
    while at + 8 <= brlyt.len() {
        let size = u32::from_be_bytes(brlyt[at + 4..at + 8].try_into().unwrap()) as usize;
        let tag = &brlyt[at..at + 4];
        if [b"pan1", b"pic1", b"txt1", b"wnd1", b"bnd1"]
            .contains(&<&[u8; 4]>::try_from(tag).unwrap())
            && at + 0x1c <= brlyt.len()
        {
            let name = &brlyt[at + 0xc..at + 0x1c];
            let end = name.iter().position(|&b| b == 0).unwrap_or(16);
            names.push(name[..end].to_vec());
        }
        if size < 8 {
            break;
        }
        at += size;
    }
    names
}

/// The state of the game's `nw4r::lyt::Pane` objects for a layout's panes. A
/// pane's 16-byte name sits at offset 0x5C of the object; before it come
/// `[alpha, global alpha, base position, flags]` (a word at 0x58), and the
/// floats translate (3), rotate (3), scale (2) and size (2) from 0x2C. Several
/// objects may carry a name (other layouts, freed ones): the objects chosen are
/// those nearest to one `RootPane`, the one that finds the most panes.
fn live_panes(ram: &[(u32, Vec<u8>)], names: &[Vec<u8>]) -> Vec<(Vec<u8>, LivePane)> {
    let float = |data: &[u8], at: usize| {
        f32::from_bits(u32::from_be_bytes(data[at..at + 4].try_into().unwrap()))
    };
    let mut found: Vec<Vec<(u32, LivePane)>> = Vec::new();
    let (base, data) = (&ram[0].0, &ram[0].1);
    for name in names {
        let mut key = name.clone();
        key.resize(17, 0);
        let mut here = Vec::new();
        let mut from = 0;
        while let Some(i) = data[from..].windows(17).position(|w| w == key.as_slice()) {
            let at = from + i;
            from = at + 1;
            if at < 0x5c + 4 {
                continue;
            }
            let object = at - 0x5c;
            let v = |offset: usize| float(data, object + offset);
            let word = &data[object + 0x58..object + 0x5c];
            let state = LivePane {
                visible: word[3] & 1 != 0,
                alpha: word[0],
                translate: [v(0x2c), v(0x30)],
                rotate_z: v(0x40),
                scale: [v(0x44), v(0x48)],
                size: [v(0x4c), v(0x50)],
            };
            let numbers = [state.translate[0], state.translate[1], state.rotate_z]
                .into_iter()
                .chain(state.scale)
                .chain(state.size);
            if word[2] <= 8 && numbers.into_iter().all(f32::is_finite) {
                here.push((base + object as u32, state));
            }
        }
        found.push(here);
    }
    let Some(root) = names.iter().position(|n| n == b"RootPane") else {
        return Vec::new();
    };
    let mut best: Vec<(Vec<u8>, LivePane)> = Vec::new();
    for (anchor, _) in &found[root] {
        let pick: Vec<_> = names
            .iter()
            .zip(&found)
            .filter_map(|(name, objects)| {
                let near = objects.iter().min_by_key(|(at, _)| at.abs_diff(*anchor))?;
                (near.0.abs_diff(*anchor) < 0x10000).then(|| (name.clone(), near.1))
            })
            .collect();
        if pick.len() > best.len() {
            best = pick;
        }
    }
    best
}

/// Draws every layout of an archive at its first frame, without text, and looks
/// in the game's quads for them in order, skipping quads that are not theirs
/// (text, other layouts). A layout whose quads all show up with the same
/// corners and pixels is the game's own drawing of it. (State words differ in
/// ways that change no pixel, so only the pixels decide.)
fn scan(game: &mut Output, ram: &[(u32, Vec<u8>)], arc: &str, adjust: f32) {
    let data = u8_archive::unpack(std::fs::read(arc).expect("the archive"), 64 << 20).unwrap();
    let archive = u8_archive::Archive::parse(&data).unwrap();
    let seen = |out: &Output| -> Vec<Quad> {
        let quads = draws(out).map(|draw| quad(out, draw));
        quads.filter(|quad| quad.corners.len() > 2).collect()
    };
    let theirs = seen(game);
    // The first quad that sits on a layout canvas.
    let found = theirs
        .iter()
        .map(|q| q.draw)
        .find_map(|draw| canvas_at(game, draw).map(|area| (draw, area)));
    let Some((first, area)) = found else {
        println!("no quad of the field sits on a layout canvas");
        return;
    };
    let depth = game.vertices[game.indices[first.first as usize] as usize].pos[2];
    let clips: Vec<(String, PictureAnimation, [u8; 32])> = archive
        .files()
        .filter(|(path, _, _)| path.ends_with(b".brlan"))
        .filter_map(|(path, _, _)| {
            let animation = PictureAnimation::from_u8(&archive, &path).ok()?;
            let head = archive.file(&path).ok()??.get(..32)?.try_into().ok()?;
            Some((String::from_utf8_lossy(&path).into_owned(), animation, head))
        })
        .collect();
    let heads: Vec<[u8; 32]> = clips.iter().map(|clip| clip.2).collect();
    let running = running_clips(ram, &heads);
    for &(clip, frame) in &running {
        println!("running: {}@{frame}", clips[clip].0);
    }
    for (path, _, _) in archive.files() {
        if !path.ends_with(b".brlyt") {
            continue;
        }
        let name = String::from_utf8_lossy(&path).into_owned();
        let groups = group_names(archive.file(&path).ok().flatten().unwrap_or(&[]));
        let root = name.split_once("/blyt/").map_or("", |(root, _)| root);
        let mut port = GpuPort::default();
        let Ok(mut layout) = port.load_rlyt_layout(&archive, &path, root.as_bytes(), first.raster)
        else {
            println!("{name}: does not load");
            continue;
        };
        layout.omit_text();
        layout.set_location_adjust([adjust, 1.0]);
        let brlyt = archive.file(&path).ok().flatten().unwrap_or(&[]);
        let names = pane_names(brlyt);
        let live = live_panes(ram, &names);
        println!(
            "{name}: {} of {} panes found in RAM",
            live.len(),
            names.len()
        );
        let Ok(mut live_layout) =
            port.load_rlyt_layout(&archive, &path, root.as_bytes(), first.raster)
        else {
            continue;
        };
        live_layout.omit_text();
        live_layout.set_location_adjust([adjust, 1.0]);
        for (pane, state) in &live {
            live_layout.set_live_pane(pane, *state);
        }
        // The clips the game has running, all together and each left out, then
        // no clip, then each clip alone at each of its frames. A clip named
        // `<layout>_<group>` plays on that group.
        let group_of = |clip: usize| {
            let stem = clips[clip]
                .0
                .rsplit('/')
                .next()
                .unwrap()
                .trim_end_matches(".brlan");
            // Groups are named `<area>_<what>`; a clip ends in the `<what>`.
            let tail = |g: &str| g.split_once('_').map_or(g.len(), |(a, _)| a.len() + 1);
            (0..groups.len())
                .filter(|&g| {
                    groups[g] != "RootGroup" && stem.ends_with(&groups[g][tail(&groups[g])..])
                })
                .max_by_key(|&g| groups[g].len())
        };
        type Try = (Vec<(usize, f32)>, bool, bool);
        let mut tries: Vec<Try> = Vec::new();
        // The game's own pane state first: clips then drive materials only.
        if !live.is_empty() {
            for grouped in [true, false] {
                tries.push((running.clone(), grouped, true));
            }
            tries.push((Vec::new(), false, true));
        }
        // Each clip on the whole layout, then on its group.
        for grouped in [false, true] {
            // Clips at frame 0 are most likely loaded, not playing.
            let moving: Vec<_> = running.iter().copied().filter(|c| c.1 > 0.0).collect();
            if !moving.is_empty() && moving.len() != running.len() {
                tries.push((moving, grouped, false));
            }
            if !running.is_empty() {
                tries.push((running.clone(), grouped, false));
                for skip in 0..running.len() {
                    let mut rest = running.clone();
                    rest.remove(skip);
                    tries.push((rest, grouped, false));
                }
            }
        }
        tries.push((Vec::new(), false, false));
        for (i, (_, animation, _)) in clips.iter().enumerate().filter(|_| live.is_empty()) {
            tries.extend(
                (0..=animation.frame_count())
                    .map(|frame| (vec![(i, f32::from(frame))], false, false)),
            );
        }
        let mut best: Option<(usize, usize, String)> = None;
        let mut result = None;
        let mut least: Option<usize> = None;
        for (attempt, grouped, use_live) in tries {
            let playing: Vec<_> = attempt
                .iter()
                .map(|&(i, frame)| GroupClip {
                    clip: AnimationFrame {
                        animation: &clips[i].1,
                        frame,
                    },
                    group: group_of(i)
                        .filter(|_| grouped)
                        .map(|g| groups[g].as_bytes()),
                })
                .collect();
            let label = if attempt.is_empty() {
                if use_live {
                    "no clip + live panes"
                } else {
                    "no clip"
                }
                .to_string()
            } else {
                let names: Vec<_> = attempt
                    .iter()
                    .map(|&(i, frame)| {
                        format!("{}@{frame}", clips[i].0.rsplit('/').next().unwrap())
                    })
                    .collect();
                let how = if grouped { " (on groups)" } else { "" };
                let panes = if use_live { " + live panes" } else { "" };
                format!("{}{how}{panes}", names.join(" + "))
            };
            if port
                .submit_animated_rlyt_clips(
                    if use_live { &live_layout } else { &layout },
                    &playing,
                    area,
                    first.scissor,
                    depth,
                )
                .is_err()
            {
                continue;
            }
            let mut host = port.take_output();
            split(&mut host);
            let ours = seen(&host);
            let same = |g: &Quad, h: &Quad| {
                let (wg, wh) = (
                    &game.shadings[g.draw.shading as usize].0,
                    &host.shadings[h.draw.shading as usize].0,
                );
                let texgens = (wg[sh::GENMODE] & 15).min(wh[sh::GENMODE] & 15) as usize;
                distance(g, h, texgens)
                    .is_some_and(|[pos, tex, color]| pos < 0.05 && tex < 0.002 && color < 1.0)
            };
            let mut at = 0;
            let mut found = Vec::new();
            for h in &ours {
                let Some(hit) = theirs[at..].iter().position(|g| same(g, h)) else {
                    break;
                };
                found.push(theirs[at + hit].draw);
                at += hit + 1;
            }
            if std::env::var("LC_DEBUG").is_ok() && use_live {
                let any = ours
                    .iter()
                    .filter(|h| theirs.iter().any(|g| same(g, h)))
                    .count();
                println!(
                    "  try {label}: {} in order, {any} anywhere, of {}",
                    found.len(),
                    ours.len()
                );
                for (i, h) in ours.iter().enumerate().take(6) {
                    println!("    host {i}: {}", describe(&host, h.draw));
                }
            }
            if least.is_none() && best.as_ref().is_none_or(|b| found.len() > b.0) {
                best = Some((found.len(), ours.len(), label.clone()));
            }
            if ours.is_empty() || found.len() != ours.len() {
                continue;
            }
            let all = std::mem::replace(
                &mut game.cmds,
                found.iter().map(|d| Cmd::Draw(*d)).collect(),
            );
            let picture = render(game).color;
            game.cmds = all;
            // A port hands its images over once, so the host's own are drawn
            // from a port that has just loaded the layout; and each side gets
            // a renderer of its own, as image IDs are not shared.
            let mut fresh = GpuPort::default();
            let Ok(mut again) =
                fresh.load_rlyt_layout(&archive, &path, root.as_bytes(), first.raster)
            else {
                continue;
            };
            again.omit_text();
            again.set_location_adjust([adjust, 1.0]);
            if use_live {
                for (pane, state) in &live {
                    again.set_live_pane(pane, *state);
                }
            }
            if fresh
                .submit_animated_rlyt_clips(&again, &playing, area, first.scissor, depth)
                .is_err()
            {
                continue;
            }
            let mut host = fresh.take_output();
            split(&mut host);
            // Images the game replaces while it runs are the game's.
            let ours: Vec<Draw> = seen(&host).iter().map(|q| q.draw).collect();
            let pairs: Vec<_> = found.iter().copied().zip(ours.iter().copied()).collect();
            let borrowed = borrow(&mut host, game, &pairs);
            // Only the quads that were compared, as on the game's side.
            host.cmds.retain(
                |cmd| matches!(cmd, Cmd::Draw(d) if ours.iter().any(|o| o.first == d.first)),
            );
            let mine = render(&host).color;
            let apart = picture
                .as_chunks::<4>()
                .0
                .iter()
                .zip(mine.as_chunks::<4>().0)
                .filter(|(p, q)| p[..3] != q[..3])
                .count();
            if apart == 0 {
                let note = if borrowed == 0 {
                    String::new()
                } else {
                    format!(", {borrowed} placeholder images borrowed from the game")
                };
                result = Some(format!("{} quads, {label}{note}", ours.len()));
                break;
            }
            if least.is_none_or(|least| apart < least) {
                least = Some(apart);
                best = Some((
                    found.len(),
                    ours.len(),
                    format!("{label}, {apart} pixels differ"),
                ));
            }
        }
        match (result, best) {
            (Some(r), _) => println!("{name}: EXACT {r}"),
            (None, Some((n, of, label))) if n > 0 => {
                println!("{name}: best {n} of {of} quads ({label})");
            }
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = |name: &'static str| {
        let at = args.iter().enumerate().filter(move |(_, arg)| *arg == name);
        at.map(|(i, _)| args[i + 1].as_str())
    };
    let get = |name| all(name).next();
    let field = get("--field").map_or(0, |n| n.parse().unwrap());
    let mut game = game_field(args.first().expect("a capture"), field);
    split(&mut game);
    let total = game.cmds.len();
    let wanted: Vec<usize> = match get("--quads") {
        Some(list) => list
            .split(',')
            .flat_map(|range| {
                let (first, count) = range.split_once(':').expect("<first>:<count>");
                let first: usize = first.parse().unwrap();
                first..first + count.parse::<usize>().unwrap()
            })
            .collect(),
        None => (0..total).collect(),
    };
    game.cmds = wanted.iter().map(|&i| game.cmds[i]).collect();
    println!("{total} quads in the field, {} taken", wanted.len());
    let picture = render(&game).color;
    if let Some(out) = get("--out") {
        save(&format!("{out}-game.png"), &picture);
    }
    if get("--scan").is_some() {
        let adjust = get("--adjust").map_or(608.0 / 832.0, |v| v.parse().unwrap());
        let ram = capture_ram(args.first().unwrap());
        for arc in all("--scan") {
            println!("== {arc}");
            scan(&mut game, &ram, arc, adjust);
        }
        return;
    }
    let Some(arc) = get("--arc") else {
        for (i, draw) in wanted.iter().zip(draws(&game)) {
            println!("{i:3}: {}", describe(&game, draw));
        }
        return;
    };

    let data = u8_archive::unpack(std::fs::read(arc).expect("the archive"), 64 << 20).unwrap();
    let archive = u8_archive::Archive::parse(&data).unwrap();
    let member = get("--layout").expect("--layout");
    let root = member.split_once("/blyt/").map_or("", |(root, _)| root);
    let first = draws(&game).next().expect("a quad");
    let depth = game.vertices[game.indices[first.first as usize] as usize].pos[2];
    let area = canvas(&game, first);
    println!(
        "canvas {area:?}, scissor {:?}, depth {depth}",
        first.scissor
    );
    let clips: Vec<_> = all("--clip")
        .map(|clip| {
            let mut parts = clip.split('@');
            let name = parts.next().unwrap();
            let frame = parts.next().expect("<member>@<frame>");
            let animation = PictureAnimation::from_u8(&archive, name.as_bytes()).unwrap();
            (animation, frame.parse::<f32>().unwrap(), parts.next())
        })
        .collect();
    let playing: Vec<_> = clips
        .iter()
        .map(|(animation, frame, group)| GroupClip {
            clip: AnimationFrame {
                animation,
                frame: *frame,
            },
            group: group.map(str::as_bytes),
        })
        .collect();
    let mut port = GpuPort::default();
    let mut layout = port
        .load_rlyt_layout(&archive, member.as_bytes(), root.as_bytes(), first.raster)
        .unwrap();
    layout.omit_text();
    let adjust = get("--adjust").map_or(608.0 / 832.0, |v| v.parse().unwrap());
    layout.set_location_adjust([adjust, 1.0]);
    port.submit_animated_rlyt_clips(&layout, &playing, area, first.scissor, depth)
        .unwrap();
    let mut host = port.take_output();
    split(&mut host);

    // The host leaves out quads beside the picture, the game does not.
    let seen = |out: &Output| -> Vec<Quad> {
        let quads = draws(out).map(|draw| quad(out, draw));
        quads.filter(|quad| quad.corners.len() > 2).collect()
    };
    let (theirs, ours) = (seen(&game), seen(&host));
    let (theirs, ours) = if args.iter().any(|arg| arg == "--borrow") {
        let pairs: Vec<_> = theirs
            .iter()
            .map(|q| q.draw)
            .zip(ours.iter().map(|q| q.draw))
            .collect();
        borrow(&mut host, &game, &pairs);
        (theirs, seen(&host))
    } else {
        (theirs, ours)
    };
    println!(
        "on screen: the game draws {} quads, the host {}",
        theirs.len(),
        ours.len()
    );
    let mut worst = [0f32; 3];
    let mut same_state = 0;
    for (i, (a, b)) in theirs.iter().zip(&ours).enumerate() {
        let [wa, wb] =
            [(&game, a), (&host, b)].map(|(out, q)| &out.shadings[q.draw.shading as usize].0);
        let texgens = (wa[sh::GENMODE] & 15).min(wb[sh::GENMODE] & 15) as usize;
        let stages = [wa, wb].map(|words| (words[sh::GENMODE] >> 10 & 15) as usize + 1);
        let shared = stages[0].min(stages[1]);
        let [wa, wb] = [wa, wb].map(|words| state(words, shared));
        let mut state: Vec<_> = (0..wa.len())
            .filter(|&word| wa[word] != wb[word])
            .map(|word| format!("word {word} {:x}/{:x}", wa[word], wb[word]))
            .collect();
        if a.draw.raster != b.draw.raster {
            state.push(format!("{:?}/{:?}", a.draw.raster, b.draw.raster));
        }
        same_state += usize::from(state.is_empty());
        let Some(found) = distance(a, b, texgens) else {
            println!("{i:3}: different shape");
            println!("     game {}", describe(&game, a.draw));
            println!("     host {}", describe(&host, b.draw));
            continue;
        };
        for (worst, found) in worst.iter_mut().zip(found) {
            *worst = worst.max(found);
        }
        let [pos, tex, color] = found;
        println!(
            "{i:3}: corners {pos:.4} px, coordinates {tex:.6}, colors {color:.2}; {}",
            state.join(", ")
        );
    }
    let [pos, tex, color] = worst;
    println!("worst: corners {pos:.4} px, coordinates {tex:.6}, colors {color:.2} of 255; same state in {same_state}");

    let ours = render(&host).color;
    let (mut sum, mut off, mut most, mut drawn) = (0u64, [0usize; 3], 0u8, 0usize);
    let mut difference = Vec::with_capacity(picture.len());
    for (p, q) in picture
        .as_chunks::<4>()
        .0
        .iter()
        .zip(ours.as_chunks::<4>().0)
    {
        let d = [0, 1, 2].map(|c| p[c].abs_diff(q[c]));
        let max = *d.iter().max().unwrap();
        sum += d.iter().map(|&d| u64::from(d).pow(2)).sum::<u64>();
        drawn += usize::from(p[..3] != [0; 3]);
        for (count, limit) in off.iter_mut().zip([0, 2, 16]) {
            *count += usize::from(max > limit);
        }
        most = most.max(max);
        difference.extend(d.map(|d| d.saturating_mul(8)));
        difference.push(255);
    }
    let mean = sum as f64 / (picture.len() / 4 * 3) as f64;
    println!(
        "{drawn} pixels not black; different {}, by more than 2 {}, by more than 16 {}; largest {most}; PSNR {:.2} dB",
        off[0],
        off[1],
        off[2],
        10.0 * (255.0f64.powi(2) / mean).log10()
    );
    if let Some(out) = get("--out") {
        save(&format!("{out}-host.png"), &ours);
        save(&format!("{out}-diff.png"), &difference);
    }
}
