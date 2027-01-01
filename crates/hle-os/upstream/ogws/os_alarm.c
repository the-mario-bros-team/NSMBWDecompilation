// SPDX-License-Identifier: CC0-1.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/OS/OSAlarm.c, InsertAlarm and DecrementerExceptionCallback.
// The dispatcher samples time and performs the division before publication.
// Keep wrapping 64-bit ticks and 32-bit links. Rust owns the pointed-to
// records and the order of stores at each interruptible block boundary.
#include <stdint.h>

typedef struct {
    uint64_t fire;
    uint64_t period;
    uint64_t start;
    uint32_t handler;
    uint32_t prev;
    uint32_t next;
} OSAlarm;

typedef struct {
    uint32_t head;
    uint32_t tail;
} OSAlarmQueue;

void ogws_alarm_arm(OSAlarm* alarm, uint64_t start, uint64_t period,
                    uint64_t count, uint32_t handler) {
    uint64_t end = start;
    end += period * count;
    alarm->handler = handler;
    alarm->fire = end;
}

void ogws_alarm_insert(OSAlarm* alarm, OSAlarm* iter, uint32_t handle,
                       uint32_t cursor) {
    alarm->prev = iter->prev;
    iter->prev = handle;
    alarm->next = cursor;
}

void ogws_alarm_append(OSAlarmQueue* queue, OSAlarm* alarm, uint32_t handle) {
    uint32_t prev;
    alarm->next = 0;
    prev = queue->tail;
    queue->tail = handle;
    alarm->prev = prev;
}

void ogws_alarm_remove_head(OSAlarmQueue* queue, const OSAlarm* alarm) {
    uint32_t next;
    next = alarm->next;
    queue->head = next;
}

uint32_t ogws_alarm_take(OSAlarm* alarm) {
    uint32_t handler;
    handler = alarm->handler;
    alarm->handler = 0;
    return handler;
}
