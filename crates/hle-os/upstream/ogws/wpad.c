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

// WPAD.c:195-225, 250-277, 448-485, 510 and 1735-1775. E1 splits
// publication, threshold comparisons and callbacks across dispatches.
// Only live counters cross the ABI. The dispatcher owns the buffer copies.
typedef struct {
    u8 rxBufIndex;
    u8 radioQuality;
    u8 radioQualityOkMs;
    u8 radioSensitivity;
    u16 copyOutCount;
    u16 comboHeld;
    u16 filterSameAcc;
    u16 filterSameDpd;
} WPADInput;

u8 ogws_wpad_completed(const WPADInput* p) {
    u8 rxBufIndex = p->rxBufIndex != 0 ? 0 : 1;
    return rxBufIndex;
}

void ogws_wpad_copy_out(WPADInput* p) {
    p->copyOutCount++;
}

void ogws_wpad_combine(WPADInput* p, u16 pressed) {
    p->comboHeld += pressed;
}

void ogws_wpad_publish(WPADInput* p, u16 a) {
    p->radioSensitivity = a;
    p->copyOutCount = 0;
}

void ogws_wpad_dwell(WPADInput* p) {
    p->radioQualityOkMs++;
}

// E1 has the reset byte in r4, normally zero.
void ogws_wpad_quality(WPADInput* p, u8 bad, u8 reset) {
    p->radioQuality = bad ? 1 : reset;
    p->radioQualityOkMs = reset;
}

u8 ogws_wpad_button_changed(u16 lhs, u16 rhs) {
    return lhs != rhs ? 1 : 0;
}

// CALC_ANALOG_NOISE_ACC and CALC_ANALOG_NOISE_DPD, unchanged-input
// branches. E1 leaves the dividend when its division produces zero
// for a zero period. Reload the threshold after the store on the Rust side.
void ogws_wpad_decay(WPADInput* p, u8 dpd, u16 period) {
    if (dpd) {
        p->filterSameDpd = period ? (p->filterSameDpd + 1) % period
                                  : p->filterSameDpd + 1;
    } else {
        p->filterSameAcc = period ? (p->filterSameAcc + 1) % period
                                  : p->filterSameAcc + 1;
    }
}

// Adapted from __SendData, WPAD.c:2184-2293 and WPADInternal.h.
// Opaque guest handles replace pointers. Command padding is explicit
// because E1 copies all 48 bytes. Rust dispatches the clock and copies.
typedef struct {
    u32 reportID;
    u8 dataBuf[21];
    u8 dataPad;
    u16 dataLength;
    u32 dstBuf;
    u16 readLength;
    u16 readPad;
    u32 readAddress;
    u32 statusReportOut;
    u32 cmdCB;
} WPADCommand;

typedef struct {
    uint64_t lastReportSendTime;
    u32 wmReadDataPtr;
    u32 wmReadAddress;
    u32 wmReadHadError;
    u32 cmdBlkCB;
    u32 wpInfoOut;
    u16 wmReadLength;
    u8 statusReqBusy;
    u8 lastReportID;
    u8 UNK_0x910;
} WPADPending;

void ogws_wpad_read_request(WPADPending* p, const WPADCommand* command) {
    p->wmReadHadError = 0;
    p->wmReadAddress = command->readAddress;
    p->wmReadLength = command->readLength;
    p->wmReadDataPtr = command->dstBuf;
}

// The E1 status store precedes the load of statusReportOut.
void ogws_wpad_status_request(WPADPending* p, const WPADCommand* command) {
    p->wpInfoOut = command->statusReportOut;
    p->statusReqBusy = 1;
}

void ogws_wpad_schedule(WPADPending* p, const WPADCommand* command, u8 reportID) {
    p->cmdBlkCB = command->cmdCB;
    p->lastReportID = reportID;
}

void ogws_wpad_deadline(WPADPending* p, uint64_t now, u32 ticks) {
    p->lastReportSendTime = now + ticks;
    p->UNK_0x910 = 0;
}

#define RPT_OUT_FLAGS 1
#define RPT_OUT_FLAG_RUMBLE 0

u8 ogws_wpad_rumble(u8 flags, u8 rumble) {
    u8 pRptData[2] = {0, flags};
    if (rumble) {
        pRptData[RPT_OUT_FLAGS] |= (1 << RPT_OUT_FLAG_RUMBLE);
    } else {
        pRptData[RPT_OUT_FLAGS] &= ~(1 << RPT_OUT_FLAG_RUMBLE);
    }
    return pRptData[RPT_OUT_FLAGS];
}

// __ClearControlBlock, WPAD.c:712-769. These stores span two system
// clock calls in E1. Use the sampled time at the second boundary.
void ogws_wpad_reset_command(WPADPending* p) {
    p->wpInfoOut = 0;
    p->cmdBlkCB = 0;
    p->statusReqBusy = 0;
}

void ogws_wpad_reset_filter(WPADInput* p) {
    p->comboHeld = 0;
    p->filterSameDpd = 0;
    p->filterSameAcc = 0;
}

void ogws_wpad_reset_read(WPADPending* p, uint64_t now) {
    p->lastReportSendTime = now;
    p->UNK_0x910 = 0;
    p->wmReadDataPtr = 0;
    p->wmReadAddress = 0;
    p->wmReadLength = 0;
    p->wmReadHadError = 0;
}

void ogws_wpad_reset_radio(WPADInput* p) {
    p->radioQuality = 1;
    p->radioQualityOkMs = 0;
    p->radioSensitivity = 0;
    p->copyOutCount = 0;
}
