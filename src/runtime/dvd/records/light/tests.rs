//! GXLightObj memory order and single-precision attenuation.
extern crate std;

use super::*;
use crate::runtime::dvd::{
    gx_get_light_dir, gx_get_light_pos, gx_init_light_attn, gx_init_light_color, gx_init_light_dir,
    gx_init_light_pos,
};
use guest_cpu::direct::Session;
use guest_mem::{Mem, NullMmio};
use std::boxed::Box;

const BASE: usize = 0x9000_3000;
const MIRROR: usize = BASE | 0x4000_0000;

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

#[test]
fn light_direction_is_captured_before_overlapping_output_stores() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        gx_init_light_dir(1.25, -2.5, -0.0, BASE);
        gx_get_light_dir(MIRROR, BASE + 0x3c, BASE + 0x34, BASE + 0x38);
        assert_eq!(platform::read_f32(BASE + 0x3c), 1.25);
        assert_eq!(platform::read_f32(BASE + 0x34), -2.5);
        assert_eq!(platform::read_u32(BASE + 0x38), (-0.0f32).to_bits());
    });
}

#[test]
fn light_position_reads_each_component_after_the_previous_store() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        gx_init_light_pos(1.0, 2.0, 3.0, BASE);
        gx_get_light_pos(BASE, MIRROR + 44, MIRROR + 48, BASE + 40);
        for i in 0..3 {
            assert_eq!(platform::read_f32(BASE + 40 + 4 * i), 1.0);
        }
    });
}

#[test]
fn light_upload_preserves_reserved_words_and_device_edits() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        for i in 0..3 {
            platform::write_u32(BASE + i * 4, 0x1234_5678);
        }
        gx_init_light_color(BASE, MIRROR);
        gx_init_light_attn(1., 2., 3., 4., 5., 6., BASE);
        gx_init_light_pos(7., 8., 9., MIRROR);
        gx_init_light_dir(-10., -11., -12., BASE);
        assert_eq!(
            Light::at(BASE).xf(),
            (
                0x1234_5678,
                [1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12.]
            )
        );
        platform::write_f32(MIRROR + 28, 22.);
        assert_eq!(Light::at(BASE).xf().1[3], 22.);
        for i in 0..3 {
            assert_eq!(platform::read_u32(BASE + i * 4), 0x1234_5678);
        }
        let short = 0x8180_0000 - 16;
        gx_init_light_color(short, BASE);
        assert_eq!(platform::read_u32(short + 12), 0x1234_5678);
    });
}

#[test]
fn spotlight_preserves_single_precision_multiply_order() {
    let k = [0., 1., 2., 4., -1000., 1000., -4., -2.];
    // 0x801C6558 multiplies the two cosine terms before scaling.
    assert_eq!(GxLight::spotlight(4, 0.34, k)[0].to_bits(), 0xbfa5_d8fc);
    // 0x801C65C8 rounds the product separately from the subtraction.
    assert_eq!(GxLight::spotlight(6, 0.34, k)[0].to_bits(), 0x3ef0_3fee);
    assert_eq!(GxLight::spotlight(0, 0.5, k), [1., 0., 0.]);
    assert_eq!(GxLight::spotlight(1, 0.5, k), [-500., 1000., 0.]);
    assert_eq!(GxLight::spotlight(2, 0.5, k), [-1., 2., 0.]);
    assert_eq!(GxLight::spotlight(3, 0.5, k), [0., -1., 2.]);
    assert_eq!(GxLight::spotlight(5, 0.5, k), [-8., 24., -16.]);
}

#[test]
fn distance_handles_all_modes_and_turns_off_at_the_boundaries() {
    let falloff = |mode, d, b| GxLight::falloff(mode, d, b, [0., 1., 0.5]);
    assert_eq!(falloff(1, 2., 0.5), [1., 0.5, 0.]);
    assert_eq!(falloff(2, 2., 0.5), [1., 0.25, 0.125]);
    assert_eq!(falloff(3, 2., 0.5), [1., 0., 0.25]);
    for (d, b) in [(-1., 0.5), (2., 0.), (2., 1.)] {
        assert_eq!(falloff(2, d, b), [1., 0., 0.]);
    }
}
