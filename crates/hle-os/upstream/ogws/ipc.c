// SPDX-License-Identifier: CC0-1.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// https://github.com/doldecomp/ogws/tree/e56d61f9d2ba2396af004d260735d7b736f21399
// Host records only. Addresses, callbacks and queue entries are opaque E1
// handles. The caller owns allocation, capacity checks, MMIO and profiling.
#include <stdint.h>

typedef uint32_t u32;

// include/revolution/IPC/ipcclt.h:96-114. The five argument words cover
// all command variants. The thread queue is owned by the scheduler.
typedef struct IPCRequest {
    u32 type, ret, fd;
    u32 args[5];
} IPCRequest;

typedef struct IPCRequestEx {
    IPCRequest base;
    u32 callback, callbackArg, reboot;
} IPCRequestEx;

// src/revolution/IPC/ipcclt.c:4-13
#define IPC_QUEUE_CAPACITY 16
typedef struct IPCRequestQueue {
    u32 sent, queued, front, back;
    u32 queue[IPC_QUEUE_CAPACITY];
} IPCRequestQueue;

// __ios_Ipc1, lines 248-270, after successful allocation.
void ogws_ipc_initialize(IPCRequestEx* out, u32 fd, u32 type, u32 callback,
                         u32 callbackArg) {
    IPCRequest* req = &out->base;
    out->callback = callback;
    out->callbackArg = callbackArg;
    out->reboot = 0;
    req->type = type;
    req->fd = fd;
}

// __ipcQueueRequest, lines 42-63. The direct block can be entered after
// the waiting test, so do not repeat it here.
void ogws_ipc_push(IPCRequestQueue* responses, u32 req) {
    responses->queue[responses->back] = req;
    responses->back = (responses->back + 1) % IPC_QUEUE_CAPACITY;
    responses->queued++;
}

// __ipcSendRequest, lines 65-95, after the mailbox write.
void ogws_ipc_advance(IPCRequestQueue* responses) {
    responses->front = (responses->front + 1) % IPC_QUEUE_CAPACITY;
    responses->sent++;
}

// IOS_ReadAsync, IOS_WriteAsync and IOS_Ioctlv, lines 386, 426, 565-587.
// E1 adds 0x80000000 in either direction, preserving null.
u32 ogws_ipc_buffer(u32 buf) {
    return buf != 0 ? buf ^ 0x80000000u : 0;
}

// src/revolution/IPC/memory.c:6-24, with handles in place of pointers.
typedef struct IPCHeapChunk {
    u32 magic, size, prev, next;
} IPCHeapChunk;

typedef struct IPCHeapDesc {
    u32 start, reserved, size, head;
} IPCHeapDesc;

// iosCreateHeap, lines 70-78. The two records are staged independently,
// since each reload of head may redirect a guest store.
void ogws_ipc_heap(IPCHeapDesc* desc, IPCHeapChunk* first, u32 base, u32 size) {
    desc->start = base;
    desc->size = size;
    desc->head = base;
    first->magic = 0xbabe0000u;
    first->size = size - sizeof(IPCHeapChunk);
    first->prev = 0;
    first->next = 0;
}

// __iosAlloc, lines 121-126. A resumed search already has the mask in r6.
u32 ogws_ipc_padding(u32 chunk, u32 align, u32 mask) {
    u32 chunkMem = chunk + sizeof(IPCHeapChunk);
    return mask & (align - (chunkMem & mask));
}
