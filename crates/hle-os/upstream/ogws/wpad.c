// SPDX-License-Identifier: CC0-1.0
// doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L185
#include <stdint.h>

typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;

// Native inputs only. No guest address or host pointer crosses the bridge.
typedef struct {
    u8 radioSensitivity;
    u16 copyOutCount;
} RadioSample;

u16 ogws_radio_average(RadioSample sample) {
    const RadioSample* p = &sample;
    // WPADiRadioSensitivity, lines 187-192.
    u32 two = 2; // some define?
    u16 a;

    a = p->radioSensitivity * 9;
    a += (u16)(p->copyOutCount * 100 / two);
    a /= 10;

    // E1 branches at MIN(100, a). The original average is still live.
    return a;
}
