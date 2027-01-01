// SPDX-License-Identifier: CC0-1.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/OS/OSMutex.c, OSLockMutex and OSUnlockMutex.
// Split at E1's interrupt and scheduler boundaries. References in the
// queue are 32-bit handles. The arguments point only to host records.
#include <stdint.h>

typedef struct {
    uint32_t thread;
    uint32_t lock;
    uint32_t next;
    uint32_t prev;
} OSMutex;

typedef struct {
    uint32_t mutex;
    struct {
        uint32_t head;
        uint32_t tail;
    } mutexQueue;
} OSThreadMutexes;

void ogws_os_lock(OSMutex* mutex, uint32_t currThread) {
    mutex->thread = currThread;
    mutex->lock++;
}

void ogws_os_recurse(OSMutex* mutex) {
    mutex->lock++;
}

void ogws_os_unlock(OSMutex* mutex) {
    mutex->lock--;
}

/* An empty queue already published its head in the preceding block.
 * Use the previously loaded tail even if another caller edited the queue. */
void ogws_os_append(OSMutex* mutex, OSThreadMutexes* currThread, OSMutex* tail,
                    uint32_t handle, uint32_t previous) {
    if (tail) {
        tail->next = handle;
    }
    mutex->prev = previous;
    mutex->next = 0;
    currThread->mutexQueue.tail = handle;
}

/* E1 updates the queue endpoints separately before releasing the owner. */
void ogws_os_release(OSMutex* mutex, OSMutex* prev, uint32_t next) {
    if (prev) {
        prev->next = next;
    }
    mutex->thread = 0;
}
