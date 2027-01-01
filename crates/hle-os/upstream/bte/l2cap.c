// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/stack/l2cap/l2c_{api,utils,csm,main,link}.c and
// include/revolution/BTE/stack/{include/l2c_api.h,l2cap/l2c_int.h}.
// Changes: E1 uses ten callback handles, separate per-link and controller
// windows and an initial signal ID of zero. Split operations at E1 memory,
// dispatch and callback boundaries. All addresses are opaque 32-bit values.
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

typedef uint8_t UINT8;
typedef uint16_t UINT16;
typedef uint32_t UINT32;

#define TRUE 1
#define LST_DISCONNECTED 0
#define HCI_INVALID_HANDLE 0xffff
#define L2C_INVALID_PSM(psm)    (((psm) & 0x0101) != 0x0001)
#define IB_CFG_DONE     0x01
#define OB_CFG_DONE     0x02

typedef struct {
    UINT32 callback[10];
} tL2CAP_APPL_INFO;

typedef struct {
    UINT8 in_use;
    UINT16 psm;
    tL2CAP_APPL_INFO api;
} tL2C_RCB;

typedef struct {
    UINT32 chnl_state, p_next_ccb, p_lcb, p_rcb;
    UINT16 local_cid, remote_cid, our_mtu, peer_mtu, flush_to;
    UINT8 config_done, local_id, remote_id, in_use;
} tL2C_CCB;

typedef struct {
    UINT32 link_state, first_ccb;
    UINT16 handle, link_flush_tout, link_xmit_quota, xmit_window;
    UINT16 sent_not_acked, queue_limit, low_water, high_water;
    UINT8 in_use, link_role, id, congested;
} tL2C_LCB;

typedef struct {
    UINT16 num_lm_acl_bufs, controller_xmit_window;
} tL2C_WINDOW;

/* L2CA_Register and l2cu_allocate_rcb. The scan stops at this slot. */
UINT8 ogws_l2c_invalid_psm(UINT16 psm)
{
    return L2C_INVALID_PSM(psm);
}

void ogws_l2c_allocate_rcb(tL2C_RCB *p_rcb, UINT16 psm)
{
    p_rcb->in_use = TRUE;
    p_rcb->psm    = psm;
}

void ogws_l2c_register(tL2C_RCB *p_rcb, const tL2CAP_APPL_INFO *p_cb_info)
{
    p_rcb->api      = *p_cb_info;
}

/* process_l2cap_cmd, incoming connection request */
void ogws_l2c_connect(tL2C_CCB *p_ccb, UINT8 id, UINT32 p_rcb, UINT16 rcid)
{
    p_ccb->remote_id = id;
    p_ccb->p_rcb = p_rcb;
    p_ccb->remote_cid = rcid;
}

/* l2c_csm_config. E1 dispatches the transition to CST_OPEN separately. */
UINT8 ogws_l2c_config(tL2C_CCB *p_ccb, UINT8 completed)
{
    if (completed == OB_CFG_DONE) {
        p_ccb->config_done |= OB_CFG_DONE;
        return p_ccb->config_done & IB_CFG_DONE;
    }
    p_ccb->config_done |= IB_CFG_DONE;
    return p_ccb->config_done & OB_CFG_DONE;
}

/* l2cu_allocate_lcb. E1 clears the record and copies the address first. */
void ogws_l2c_allocate_lcb(tL2C_LCB *p_lcb)
{
    p_lcb->in_use          = TRUE;
    p_lcb->link_state      = LST_DISCONNECTED;
    p_lcb->handle          = HCI_INVALID_HANDLE;
    p_lcb->link_flush_tout = 0xFFFF;
    p_lcb->sent_not_acked = 0;
    p_lcb->id = 0;
}

/* l2cu_send_peer_config_req. Preserve E1's byte wraparound. */
void ogws_l2c_config_request(tL2C_CCB *p_ccb, tL2C_LCB *p_lcb)
{
    p_lcb->id++;
    p_ccb->local_id = p_lcb->id;
}

/* l2c_link_process_num_bufs and the transmit/completion paths. E1
 * consumes a link credit before the global one. Return full register
 * intermediates even though the counters themselves are halfwords. */
void ogws_l2c_buffers(tL2C_WINDOW *cb, UINT16 num_lm_acl_bufs)
{
    cb->num_lm_acl_bufs = cb->controller_xmit_window = num_lm_acl_bufs;
}

void ogws_l2c_quota(tL2C_LCB *p_lcb, UINT16 quota)
{
    p_lcb->link_xmit_quota = p_lcb->xmit_window = quota;
}

UINT32 ogws_l2c_send(tL2C_LCB *p_lcb)
{
    UINT32 before = p_lcb->xmit_window;
    p_lcb->xmit_window--;
    p_lcb->sent_not_acked++;
    return before - 1u;
}

UINT32 ogws_l2c_debit(tL2C_WINDOW *cb)
{
    UINT32 before = cb->controller_xmit_window;
    cb->controller_xmit_window--;
    return before - 1u;
}

void ogws_l2c_restore(tL2C_LCB *p_lcb, UINT16 num_sent)
{
    p_lcb->xmit_window += num_sent;
}

UINT32 ogws_l2c_credit(tL2C_WINDOW *cb, UINT32 num_sent)
{
    UINT32 before = cb->controller_xmit_window;
    cb->controller_xmit_window += num_sent;
    return before + num_sent;
}
