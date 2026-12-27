//! A native-resolution startup probe for renderers without a vertex capability API.

use render::{Backend, Options, Res, EFB_H, EFB_W};

const GREEN: [u8; 4] = [0, 255, 0, 255];

pub(super) fn options() -> Options {
    Options {
        scale: 1.0,
        efb_copies_to_ram: false,
        ..Options::default()
    }
}

fn fixture() -> gx::Output {
    let mut fifo = Vec::new();
    // Direct XYZ float and RGBA8888 vertices.
    for (reg, value) in [
        (0x50, (1u32 << 9) | (1 << 13)),
        (0x70, 1 | (4 << 1) | (5 << 14)),
    ] {
        fifo.extend([0x08, reg]);
        fifo.extend(value.to_be_bytes());
    }
    let f = f32::to_bits;
    let one = f(1.0);
    for (address, words) in [
        (0u32, &[one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0][..]),
        (
            0x101a,
            &[f(320.0), f(264.0), f(16_777_216.0), f(662.0), f(606.0), 0],
        ),
        (
            0x1020,
            &[f(1.0 / 320.0), f(-1.0), f(1.0 / 264.0), f(-1.0), one, 0, 1],
        ),
        (0x1009, &[1]),
        (0x100e, &[1]),
        (0x1010, &[1]),
    ] {
        fifo.push(0x10);
        fifo.extend(((words.len() as u32 - 1) << 16 | address).to_be_bytes());
        for word in words {
            fifo.extend(word.to_be_bytes());
        }
    }
    // Full EFB scissor, unlit vertex colour, no depth test or blending.
    for (reg, value) in [
        (0x59u32, 171 | (171 << 10)),
        (0x20, 342 | (342 << 12)),
        (0x21, 869 | (981 << 12)),
        (0x00, 1 << 4),
        (0x28, 0),
        (0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 10 | (1 << 19)),
        (
            0xc1,
            (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19),
        ),
        (0xf6, 4),
        (0xf7, 14),
        (0xf3, (7 << 16) | (7 << 19)),
        (0x41, 0x18),
        (0x40, 0),
        (0x43, 1),
    ] {
        fifo.push(0x61);
        fifo.extend((reg << 24 | value).to_be_bytes());
    }
    fifo.extend([0x80, 0, 4]);
    for (x, y) in [(8.0, 8.0), (32.0, 8.0), (32.0, 32.0), (8.0, 32.0)] {
        for coord in [x, y, 0.5] {
            fifo.extend(f(coord).to_be_bytes());
        }
        fifo.extend(GREEN);
    }

    let mut gpu = gx::Gpu::default();
    gpu.records_next = false;
    gpu.take_output();
    gpu.gpu_vertices = true;
    let mem = guest_mem::Mem::new(Box::new(guest_mem::NullMmio));
    gpu.feed(&fifo, &mem.view(), &mut Vec::new());
    gpu.take_output()
}

pub(super) fn check(renderer: &mut dyn Backend) -> Res<()> {
    let out = fixture();
    // The first pulled draw's encoded indices are small enough to reference
    // ordinary vertices. Old implementations safely draw a degenerate quad.
    let fallback = [gx::Vertex {
        pos: [0.0, 0.0, 0.0, 1.0],
        ..Default::default()
    }; 4];
    if out.pull_draws.len() != 1
        || out.indices.len() != 6
        || out.indices.iter().any(|&i| i as usize >= fallback.len())
    {
        return Err("the vertex probe could not build a safe pulled draw".into());
    }
    renderer.render(&out, &fallback, true, 0, EFB_W, EFB_H)?;
    let efb = renderer.efb_snapshot()?;
    let inside = (16 * EFB_W as usize + 16) * 4;
    if efb.color.get(inside..inside + 4) != Some(&GREEN) || efb.color.get(..4) == Some(&GREEN) {
        return Err("the pulled draw did not produce the expected EFB pixels".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::RendererChoice;

    #[test]
    fn fixture_has_one_draw_and_valid_fallback_indices() {
        let out = fixture();
        assert_eq!(out.pull_draws.len(), 1);
        assert_eq!(out.indices, [0, 1, 2, 0, 2, 3]);
        assert!(out.vertices.is_empty());
    }

    #[test]
    #[ignore = "requires a GPU backend; set NSMBW_TEST_LEGACY_VERTEX_PULL for pre-handoff Direct3D"]
    fn vertex_pull_is_detected_from_efb_pixels() {
        let choice = std::env::var("NSMBW_TEST_RENDERER")
            .ok()
            .map(|api| RendererChoice::parse(&api).expect("known renderer"))
            .unwrap_or(RendererChoice::Vulkan);
        let renderer = crate::gfx::headless(choice, options()).unwrap();
        let actual = crate::gfx::check_vertex_pull(renderer.as_ref());
        if std::env::var_os("NSMBW_TEST_LEGACY_VERTEX_PULL").is_some() {
            assert_eq!(
                actual.unwrap_err().to_string(),
                "the pulled draw did not produce the expected EFB pixels"
            );
        } else {
            actual.unwrap();
        }
    }
}
