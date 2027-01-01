// SPDX-License-Identifier: CC0-1.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/OS/OSThread.c and include/revolution/OS/OSThread.h.
// Only the scheduling part of OSThread is shared with C. Pointers in RAM
// are opaque handles. E1 publishes the fields separately around callbacks.
#include <stdint.h>

enum {
    OS_THREAD_STATE_READY = 1,
    OS_THREAD_STATE_RUNNING = 2,
    OS_THREAD_DETACHED = 1,
    OS_PRIORITY_MAX = 31
};

typedef struct {
    uint16_t state;
    uint16_t flags;
    int32_t suspend;
    int32_t priority;
    int32_t base;
    uint32_t val;
    uint32_t queue;
    uint32_t next;
    uint32_t prev;
} OSThreadRun;

typedef struct {
    uint32_t head;
    uint32_t tail;
} OSThreadQueue;

void ogws_os_create_thread(OSThreadRun* thread, int32_t prio, uint16_t flags) {
    thread->state = OS_THREAD_STATE_READY;
    thread->flags = flags & OS_THREAD_DETACHED;
    thread->base = prio;
    thread->priority = prio;
    thread->suspend = 1;
    thread->val = 0xFFFFFFFF;
}

void ogws_os_init_thread(OSThreadRun* thread) {
    thread->state = OS_THREAD_STATE_RUNNING;
    thread->flags = OS_THREAD_DETACHED;
    thread->base = 16;
    thread->priority = 16;
    thread->suspend = 0;
    thread->val = 0xFFFFFFFF;
}

/* SetRun, after the block that updates the old tail or the queue head.
 * The wakeup entry may have a nonzero end marker in r6 on block entry. */
void ogws_os_set_run(OSThreadRun* thread, OSThreadQueue* queue, uint32_t handle,
                     uint32_t previous, uint32_t end) {
    thread->prev = previous;
    thread->next = end;
    queue->tail = handle;
}

/* SetRun / UnsetRun. Model slw's six-bit count for non-SDK inputs too. */
uint32_t ogws_os_run_bit(uint32_t value, uint32_t priority) {
    uint32_t shift = (OS_PRIORITY_MAX - priority) & 63;
    return shift < 32 ? value << shift : 0;
}

/* One iteration of __OSGetEffectivePriority. E1 reloads the next mutex
 * through its handle after inspecting the waiting thread. */
int32_t ogws_os_effective_priority(int32_t prio, int32_t waiter) {
    if (waiter < prio) {
        prio = waiter;
    }
    return prio;
}
