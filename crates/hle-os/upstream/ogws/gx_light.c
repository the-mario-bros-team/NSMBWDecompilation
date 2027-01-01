// SPDX-License-Identifier: CC0-1.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// https://github.com/doldecomp/ogws/tree/e56d61f9d2ba2396af004d260735d7b736f21399
// E1 supplies the original constants and cosine result. All pointers below
// reference host float arrays for the duration of a single call.
#include <stdint.h>

typedef float f32;

// include/revolution/GX/GXTypes.h, lines 292-297 and 486-494
typedef enum _GXDistAttnFn {
    GX_DA_OFF,
    GX_DA_GENTLE,
    GX_DA_MEDIUM,
    GX_DA_STEEP
} GXDistAttnFn;

typedef enum _GXSpotFn {
    GX_SP_OFF,
    GX_SP_FLAT,
    GX_SP_COS,
    GX_SP_COS2,
    GX_SP_SHARP,
    GX_SP_RING1,
    GX_SP_RING2
} GXSpotFn;

// src/revolution/GX/GXLight.c, GXInitLightSpot, lines 46-90
void ogws_gx_spot(f32* out, int32_t fn, f32 rad, const f32* k) {
    f32 a, b, c, d;
    const f32 zero = k[0], one = k[1], two = k[2], four = k[3];
    const f32 negFlat = k[4], flat = k[5], negFour = k[6], negTwo = k[7];

    switch (fn) {
    case GX_SP_FLAT:
        a = negFlat * rad;
        b = flat;
        c = zero;
        break;
    case GX_SP_COS:
        b = one / (one - rad);
        a = -rad * b;
        c = zero;
        break;
    case GX_SP_COS2:
        c = one / (one - rad);
        a = zero;
        b = -rad * c;
        break;
    case GX_SP_SHARP:
        d = one / ((one - rad) * (one - rad));
        a = (rad * (rad - two)) * d;
        b = two * d;
        c = -d;
        break;
    case GX_SP_RING1:
        d = one / ((one - rad) * (one - rad));
        c = negFour * d;
        a = c * rad;
        b = four * (one + rad) * d;
        break;
    case GX_SP_RING2:
        d = one / ((one - rad) * (one - rad));
        // E1 rounds the last multiply before fsubs at 0x801C65D4.
        {
            volatile f32 product = two * rad * rad * d;
            a = one - product;
        }
        b = four * rad * d;
        c = negTwo * d;
        break;
    case GX_SP_OFF:
    default:
        a = one;
        b = zero;
        c = zero;
        break;
    }

    out[0] = a;
    out[1] = b;
    out[2] = c;
}

// src/revolution/GX/GXLight.c, GXInitLightDistAttn, lines 98-132
void ogws_gx_distance(f32* out, uint32_t fn, f32 distance, f32 brightness,
                      f32 zero, f32 one, f32 half) {
    f32 a, b, c;

    if (distance < zero) {
        fn = GX_DA_OFF;
    }

    if (brightness <= zero || brightness >= one) {
        fn = GX_DA_OFF;
    }

    switch (fn) {
    case GX_DA_GENTLE:
        a = one;
        b = (one - brightness) / (brightness * distance);
        c = zero;
        break;
    case GX_DA_MEDIUM:
        a = one;
        b = (half * (one - brightness)) / (brightness * distance);
        c = (half * (one - brightness)) / (distance * (brightness * distance));
        break;
    case GX_DA_STEEP:
        a = one;
        b = zero;
        c = (one - brightness) / (distance * (brightness * distance));
        break;
    case GX_DA_OFF:
    default:
        a = one;
        b = zero;
        c = zero;
        break;
    }

    out[0] = a;
    out[1] = b;
    out[2] = c;
}
