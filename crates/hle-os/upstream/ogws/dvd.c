// SPDX-License-Identifier: CC0-1.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// https://github.com/doldecomp/ogws/tree/e56d61f9d2ba2396af004d260735d7b736f21399
// include/revolution/DVD/dvd.h:63-76. Handles are guest words. The caller
// keeps callback dispatch, the command queue and cache operations in E1 order.
#include <stdint.h>

typedef uint32_t u32;

typedef struct DVDCommandBlock {
    u32 next, prev, command, state, offset, length;
    u32 addr, transferSize, transferTotal, id, callback, userData;
} DVDCommandBlock;

// src/revolution/DVD/dvd.c:60-74
enum { COMMAND_READ = 1, COMMAND_INQUIRY = 14 };

// DVDReadAbsAsyncPrio, lines 1616-1625, before issueCommand.
void ogws_dvd_read(DVDCommandBlock* block, u32 dst, u32 size, u32 offset,
                   u32 callback) {
    block->command = COMMAND_READ;
    block->addr = dst;
    block->length = size;
    block->offset = offset;
    block->transferTotal = 0;
    block->callback = callback;
}

// DVDInquiryAsync, lines 1628-1636. E1 DVDDriveInfo is 32 bytes.
void ogws_dvd_inquiry(DVDCommandBlock* block, u32 info, u32 callback) {
    block->command = COMMAND_INQUIRY;
    block->addr = info;
    block->length = 32;
    block->transferTotal = 0;
    block->callback = callback;
}
