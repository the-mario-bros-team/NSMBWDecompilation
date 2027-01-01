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

// Adapted from WPAD.c:2501-2584 (__GetCmdNumber, WPADiClearQueue,
// WPADiPushCommand and WPADiPopCommand). Split at E1 interrupt, memset and memcpy calls. Keep
// the buffer as a 32-bit handle and return the untruncated register result
// beside the narrowed cursor. No host pointer is made from a Wii address.
typedef int8_t s8;
typedef struct {
    s8 front;
    s8 back;
    u32 buffer;
    u32 capacity;
} WPADCommandQueue;

s8 ogws_wpad_difference(const WPADCommandQueue* pQueue) {
    s8 remain;
    remain = pQueue->back - pQueue->front;
    return remain;
}

// Only the negative branch reaches this block. The interrupted count lives
// in a register, even if the two cursors have changed since the subtraction.
u32 ogws_wpad_wrap(const WPADCommandQueue* pQueue, u32 remain) {
    remain += pQueue->capacity;
    return remain;
}

u32 ogws_wpad_push(WPADCommandQueue* pQueue) {
    u32 next = (u32)pQueue->back == pQueue->capacity - 1 ? 0 : pQueue->back + 1;
    pQueue->back = (s8)next;
    return next;
}

u32 ogws_wpad_pop(WPADCommandQueue* pQueue) {
    u32 next = (u32)pQueue->front == pQueue->capacity - 1 ? 0 : pQueue->front + 1;
    pQueue->front = (s8)next;
    return next;
}

void ogws_wpad_clear(WPADCommandQueue* pQueue) {
    pQueue->front = 0;
    pQueue->back = 0;
}

// WPADiManageHandler, lines 697-703. Widen the counters until the three
// guest stores so an overflowing update remains visible to the caller.
typedef struct {
    u32 sense;
    u32 check;
    u32 afh;
} WPADTimers;

void ogws_wpad_tick(WPADTimers* p) {
    p->sense = p->sense == 10 ? 0 : p->sense + 1;
    p->check = p->check == 5 ? 0 : p->check + 1;
    p->afh = p->afh == 60000 ? 0 : p->afh + 1;
}
