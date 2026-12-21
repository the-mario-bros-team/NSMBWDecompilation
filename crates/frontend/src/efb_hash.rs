//! Opt-in framebuffer parity checks for scripted headless runs.

use std::num::NonZeroU64;

use crate::settings::RendererChoice;

pub struct EfbHash {
    renderer: crate::gfx::Renderer,
    interval: NonZeroU64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FrameHashes {
    pub efb: u64,
    pub xfb: Option<u64>,
}

impl FrameHashes {
    pub(crate) fn report_sample(
        &self,
        index: u64,
        [models, layouts]: [u64; 2],
        mut report: impl FnMut(std::fmt::Arguments<'_>),
    ) {
        report(format_args!(
            "efb hash after field {index}: {:016x}",
            self.efb
        ));
        match self.xfb {
            Some(digest) => report(format_args!("xfb hash after field {index}: {digest:016x}")),
            None => report(format_args!("xfb hash after field {index}: none")),
        }
        for (kind, replacements) in [("model", models), ("layout", layouts)] {
            if replacements != 0 {
                report(format_args!(
                    "native GX {kind} at field {index}: replacements={replacements}"
                ));
            }
        }
    }
}

impl EfbHash {
    pub fn new(choice: RendererChoice, interval: NonZeroU64) -> Result<Self, String> {
        let renderer = crate::gfx::headless(
            choice,
            render::Options {
                scale: 1.0,
                vsync: false,
                pipeline_cache: None,
                efb_copies_to_ram: false,
            },
        )?;
        println!(
            "efb renderer: {} ({}) at 1x",
            renderer.api().name(),
            renderer.device_name()
        );
        Ok(Self { renderer, interval })
    }

    /// Render every field so the next field can use this field's GPU copies.
    /// Readback is limited to sampled fields and never feeds the guest.
    pub fn draw_field(
        &mut self,
        index: u64,
        xfb: u32,
        out: &gx::Output,
    ) -> Result<Option<FrameHashes>, String> {
        self.renderer
            .render(out, &out.vertices, true, xfb, 0, 0)
            .map_err(|e| format!("EFB render at field {index}: {e}"))?;
        self.renderer.evict(&out.evicted);
        if !index.is_multiple_of(self.interval.get()) {
            return Ok(None);
        }
        let snapshot = self
            .renderer
            .efb_snapshot()
            .map_err(|e| format!("EFB readback after field {index}: {e}"))?;
        let efb = digest(&snapshot)?;
        let xfb = self
            .renderer
            .xfb_snapshot(render::XfbSelection::Presented(xfb))
            .map_err(|e| format!("XFB readback after field {index}: {e}"))?
            .map(|copy| {
                let size = copy
                    .width
                    .to_le_bytes()
                    .into_iter()
                    .chain(copy.height.to_le_bytes());
                hash_bytes(size.chain(copy.rgba))
            });
        Ok(Some(FrameHashes { efb, xfb }))
    }

    pub fn finish(&mut self) -> Result<(), String> {
        self.renderer
            .finish()
            .map_err(|e| format!("EFB renderer: {e}"))?;
        let errors = render::validation_errors();
        if errors != 0 {
            return Err(format!("EFB renderer reported {errors} validation errors"));
        }
        Ok(())
    }
}

/// FNV-1a over native-size RGBA8 bytes followed by depth as little-endian u32s.
fn digest(snapshot: &render::EfbSnapshot) -> Result<u64, String> {
    let pixels = (render::EFB_W * render::EFB_H) as usize;
    if snapshot.color.len() != pixels * 4 || snapshot.depth.len() != pixels {
        return Err(format!(
            "invalid EFB readback size: {} color bytes and {} depth values",
            snapshot.color.len(),
            snapshot.depth.len()
        ));
    }
    let bytes = snapshot
        .color
        .iter()
        .copied()
        .chain(snapshot.depth.iter().flat_map(|depth| depth.to_le_bytes()));
    Ok(hash_bytes(bytes))
}

fn hash_bytes(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
#[path = "gx_capture_fixture.rs"]
mod gx_capture_fixture;

#[cfg(test)]
mod tests {
    use super::*;
    use gx::host_layout::{Quad, Viewport};
    use gx::{sh, Output, Raster, Rect, Shading, NO_TEXTURE, SHADING_WORDS};

    fn frame(quads: &[Quad], batched: bool) -> Output {
        let pixels = Rect {
            x: 0,
            y: 0,
            w: render::EFB_W,
            h: render::EFB_H,
        };
        let viewport = Viewport {
            logical_size: [gx::EFB_WIDTH, gx::EFB_HEIGHT],
            pixels,
        };
        let raster = Raster {
            blend: 0x18,
            zmode: 1 | (7 << 1) | 0x10,
            cull: 0,
            efb_alpha: true,
        };
        let mut words = [0; SHADING_WORDS];
        words[sh::TEX..sh::TEX + 8].fill(NO_TEXTURE);
        words[sh::ENV] = (15 << 12) | (15 << 8) | (15 << 4) | 10 | (1 << 19);
        words[sh::ENV + 1] = (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19);
        words[sh::KSEL] = 4;
        words[sh::KSEL + 1] = 14;
        words[sh::ALPHA_TEST] = (7 << 16) | (7 << 19);
        words[sh::PE_CONTROL] = 1;
        words[sh::BLEND] = raster.blend;
        let mut out = Output::default();
        if batched {
            out.append_layout_quads(viewport, quads, Shading(words), raster, pixels)
                .unwrap();
        } else {
            for &quad in quads {
                out.append_layout_quad(viewport, quad, Shading(words), raster, pixels)
                    .unwrap();
            }
        }
        out
    }

    #[test]
    fn efb_digest_includes_color_depth_and_shape() {
        let pixels = (render::EFB_W * render::EFB_H) as usize;
        let mut snapshot = render::EfbSnapshot {
            color: vec![0; pixels * 4],
            depth: vec![0; pixels],
        };
        let baseline = digest(&snapshot).unwrap();
        snapshot.color[3] = 1;
        assert_ne!(digest(&snapshot).unwrap(), baseline);
        snapshot.color[3] = 0;
        snapshot.depth[0] = 0x80_0000;
        assert_ne!(digest(&snapshot).unwrap(), baseline);
        snapshot.color.pop();
        assert!(digest(&snapshot).is_err());
    }

    #[test]
    fn headless_efb_hash_tracks_pixels_across_command_batching_and_unsampled_fields() {
        let choice = std::env::var("NSMBW_TEST_RENDERER")
            .ok()
            .and_then(|name| RendererChoice::parse(&name))
            .unwrap_or(RendererChoice::Vulkan);
        let interval = NonZeroU64::new(2).unwrap();
        let mut baseline = match EfbHash::new(choice, interval) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipped: {error}");
                return;
            }
        };
        let mut candidate = EfbHash::new(choice, interval).unwrap();
        let red = Quad {
            bounds: [[0.0; 2], [32.0; 2]],
            uv: [[0.0; 2], [1.0; 2]],
            color: [1.0, 0.0, 0.0, 1.0],
            depth: 0.5,
        };
        let blue = Quad {
            bounds: [[16.0, 0.0], [48.0, 32.0]],
            color: [0.0, 0.0, 1.0, 1.0],
            depth: 0.25,
            ..red
        };
        let individual = frame(&[red, blue], false);
        let batch = frame(&[red, blue], true);
        assert_ne!(individual.digest(), batch.digest());
        let expected = baseline.draw_field(0, 0, &individual).unwrap().unwrap();
        assert_eq!(expected.xfb, None);
        assert_eq!(
            candidate.draw_field(0, 0, &batch).unwrap().as_ref(),
            Some(&expected)
        );

        let changed = frame(
            &[
                red,
                Quad {
                    depth: 0.75,
                    ..blue
                },
            ],
            true,
        );
        assert_eq!(candidate.draw_field(1, 0, &changed).unwrap(), None);
        let changed = candidate
            .draw_field(2, 0, &Output::default())
            .unwrap()
            .unwrap();
        assert_ne!(changed, expected);
        let original_pixels = baseline.renderer.efb_snapshot().unwrap();
        let changed_pixels = candidate.renderer.efb_snapshot().unwrap();
        let overlap = 8 * render::EFB_W as usize + 24;
        assert!(original_pixels.color == changed_pixels.color);
        assert_eq!(original_pixels.depth[overlap], 0x40_0000);
        assert_eq!(changed_pixels.depth[overlap], 0xc0_0000);

        let addr = 0x0100_0000;
        let copied = |quad| {
            let mut out = frame(&[quad], true);
            let src = Rect {
                x: 0,
                y: 0,
                w: 32,
                h: 32,
            };
            out.cmds.push(gx::Cmd::CopyXfb {
                src,
                addr,
                height: 32,
            });
            out.cmds.push(gx::Cmd::Clear(gx::Clear {
                rect: Rect {
                    w: render::EFB_W,
                    h: render::EFB_H,
                    ..src
                },
                color: [0; 4],
                z: 0xff_ffff,
                color_update: true,
                alpha_update: true,
                z_update: true,
            }));
            out
        };
        let red_copy = baseline.draw_field(4, addr, &copied(red)).unwrap().unwrap();
        let green_copy = candidate
            .draw_field(
                4,
                addr,
                &copied(Quad {
                    color: [0.0, 1.0, 0.0, 1.0],
                    ..red
                }),
            )
            .unwrap()
            .unwrap();
        assert_eq!(green_copy.efb, red_copy.efb);
        assert_ne!(green_copy.xfb.unwrap(), red_copy.xfb.unwrap());
        baseline.finish().unwrap();
        candidate.finish().unwrap();
    }
}
