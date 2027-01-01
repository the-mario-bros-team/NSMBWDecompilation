// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/gki/common/gki_buffer.c, REVOLUTION queue operations.
// Changes: endpoints and links are 32-bit handles. Rust supplies the
// corresponding host records and dispatches the integrity checks and
// interrupt calls separately. The header keeps only the fields used here.
/******************************************************************************
 *
 *  Copyright (C) 1999-2012 Broadcom Corporation
 *
 *  Licensed under the Apache License, Version 2.0 (the "License");
 *  you may not use this file except in compliance with the License.
 *  You may obtain a copy of the License at:
 *
 *  http://www.apache.org/licenses/LICENSE-2.0
 *
 *  Unless required by applicable law or agreed to in writing, software
 *  distributed under the License is distributed on an "AS IS" BASIS,
 *  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 *  See the License for the specific language governing permissions and
 *  limitations under the License.
 *
 ******************************************************************************/
#include <stdint.h>

#define BUFFER_HDR_SIZE 8u
#define BUF_STATUS_UNLINKED 1
#define BUF_STATUS_QUEUED 2

typedef struct {
    uint32_t p_first;
    uint32_t p_last;
    uint16_t count;
} BUFFER_Q;

typedef struct {
    uint32_t p_next;
    uint8_t status;
} BUFFER_HDR_T;

void ogws_gki_init_q(BUFFER_Q *p_q)
{
    p_q->p_first = p_q->p_last = 0;
    p_q->count = 0;

    return;
}

void ogws_gki_enqueue(BUFFER_Q *p_q, uint32_t p_buf, BUFFER_HDR_T *p_hdr,
                      BUFFER_HDR_T *p_last_hdr)
{
    if (p_q->p_first)
        p_last_hdr->p_next = p_buf - BUFFER_HDR_SIZE;
    else
        p_q->p_first = p_buf;

    p_q->p_last = p_buf;
    p_q->count++;

    p_hdr->p_next = 0;
    p_hdr->status = BUF_STATUS_QUEUED;
}

void ogws_gki_dequeue(BUFFER_Q *p_q, BUFFER_HDR_T *p_hdr)
{
    if (p_hdr->p_next)
        p_q->p_first = p_hdr->p_next + BUFFER_HDR_SIZE;
    else
    {
        p_q->p_first = 0;
        p_q->p_last  = 0;
    }

    p_q->count--;

    p_hdr->p_next = 0;
    p_hdr->status = BUF_STATUS_UNLINKED;
}

// GKI_send_msg and GKI_read_mbox from the same file. A single mailbox
// represents the selected OSTaskQFirst / OSTaskQLast pair. The caller
// handles the task query, branch checks, events and guest stores.
typedef struct {
    uint32_t first;
    uint32_t last;
} MAILBOX;

typedef struct {
    uint32_t block;
    uint32_t p_next;
    uint8_t status;
    uint8_t task_id;
} MESSAGE;

void ogws_gki_send_msg(MAILBOX *box, uint8_t task_id, MESSAGE *p_hdr,
                       MESSAGE *previous)
{
    if (box->first)
        previous->p_next = p_hdr->block;
    else
        box->first = p_hdr->block;

    box->last = p_hdr->block;
    p_hdr->p_next = 0;
    p_hdr->status = BUF_STATUS_QUEUED;
    p_hdr->task_id = task_id;
}

uint32_t ogws_gki_read_mbox(MAILBOX *box, MESSAGE *p_hdr)
{
    box->first = p_hdr->p_next;
    p_hdr->p_next = 0;
    p_hdr->status = BUF_STATUS_UNLINKED;

    return p_hdr->block + BUFFER_HDR_SIZE;
}
