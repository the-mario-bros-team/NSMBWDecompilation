// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// include/revolution/BTE/stack/include/bt_types.h and
// src/revolution/BTE/stack/{hcic/hcicmds.c,btu/btu_hcif.c}.
// Changes: factor out command parameters, use host-owned packet bytes,
// and split credit updates at E1's queue and interrupt boundaries.
// The command window and buffer length are halfwords on this target.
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

#define HCIC_PREAMBLE_SIZE 3
#define UINT16_TO_STREAM(p, u16) {*(p)++ = (uint8_t)(u16); *(p)++ = (uint8_t)((u16) >> 8);}
#define UINT8_TO_STREAM(p, u8)   {*(p)++ = (uint8_t)(u8);}
#define ARRAY_TO_STREAM(p, a, len) {int ijk; for (ijk = 0; ijk < len; ijk++) *(p)++ = (uint8_t) a[ijk];}
#define STREAM_TO_UINT8(u8, p)   {u8 = (uint8_t)(*(p)); (p) += 1;}
#define STREAM_TO_UINT16(u16, p) {u16 = ((uint16_t)(*(p)) + (((uint16_t)(*((p) + 1))) << 8)); (p) += 2;}

typedef struct
{
    uint16_t          event;
    uint16_t          len;
    uint16_t          offset;
    uint16_t          layer_specific;
} BT_HDR;

typedef struct {
    BT_HDR header;
    uint8_t stream[HCIC_PREAMBLE_SIZE + UINT8_MAX];
} HCI_PACKET;

typedef struct {
    uint16_t queued;
    uint16_t cmd_window;
} HCI_WINDOW;

/* Shared btsnd_hcic_* preamble. Name and vendor commands provide their
 * parameters later, possibly after another guest call. */
void ogws_hcic_command(HCI_PACKET *packet, uint16_t opcode, uint16_t length,
                       const uint8_t *params, uint8_t count)
{
    BT_HDR *p = &packet->header;
    uint8_t *pp = packet->stream;

    p->len    = HCIC_PREAMBLE_SIZE + length;
    p->offset = 0;

    UINT16_TO_STREAM (pp, opcode);
    UINT8_TO_STREAM (pp, length);
    ARRAY_TO_STREAM (pp, params, count);
}

/* btu_hcif_store_cmd and completion paths both sample two bytes. */
uint16_t ogws_btu_opcode(const HCI_PACKET *packet)
{
    const uint8_t *p = packet->stream;
    uint16_t opcode;
    STREAM_TO_UINT16 (opcode, p);
    return opcode;
}

void ogws_btu_event(const HCI_PACKET *packet, uint8_t *code, uint8_t *length)
{
    const uint8_t *p = packet->stream;
    uint8_t hci_evt_code, hci_evt_len;
    STREAM_TO_UINT8  (hci_evt_code, p);
    STREAM_TO_UINT8  (hci_evt_len, p);
    *code = hci_evt_code;
    *length = hci_evt_len;
}

/* btu_hcif_send_cmd. Return the full intermediate for the E1 register. */
uint32_t ogws_btu_refill(HCI_WINDOW *p_hci_cmd_cb)
{
    uint32_t count = p_hci_cmd_cb->queued + 1u;
    p_hci_cmd_cb->cmd_window = (uint16_t)count;
    return count;
}

uint32_t ogws_btu_send(HCI_WINDOW *p_hci_cmd_cb)
{
    uint32_t before = p_hci_cmd_cb->cmd_window;
    p_hci_cmd_cb->cmd_window--;
    return before - 1u;
}

void ogws_btu_complete(HCI_WINDOW *p_hci_cmd_cb, uint8_t credits)
{
    const uint8_t *p = &credits;
    STREAM_TO_UINT8  (p_hci_cmd_cb->cmd_window, p);
}
