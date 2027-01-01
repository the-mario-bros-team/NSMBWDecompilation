// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/bta/hh/bta_hh_{api,act,main,utils}.c and
// include/revolution/BTE/bta/hh/bta_hh_int.h.
// Changes: use the Revolution arguments, split BT_HDR from message fields,
// and return to Rust at E1 stores, calls and dispatch boundaries. Callback
// and buffer addresses are opaque UINT32 values. No global BTA state.
/******************************************************************************
 *
 *  Copyright (C) 2005-2012 Broadcom Corporation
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
#include "bt_types.h"

typedef uint8_t UINT8;
typedef uint16_t UINT16;
typedef uint32_t UINT32;

#define TRUE 1
#define BTA_HH_MAX_KNOWN 16
#define BTA_HH_INVALID_HANDLE 255
#define BTA_HH_API_WRITE_DEV_EVT 0x1708
#define BTA_HH_API_MAINT_DEV_EVT 0x170a
#define BTA_HH_API_ENABLE_EVT 0x170c
#define BTA_HH_ADD_DEV_EVT 11
#define HID_TRANS_DATA 10
#define BTA_HH_RPTT_OUTPUT 2

typedef struct {
    UINT8 addr[6];
    UINT16 attr_mask;
    UINT8 index, sub_class, app_id, hid_handle, in_use;
    UINT8 incoming_conn, opened, mode, state;
} tBTA_HH_DEV_CB;

typedef struct {
    UINT32 p_cback;
    UINT8 cb_index[BTA_HH_MAX_KNOWN];
    UINT8 cnt_num;
} tBTA_HH_CB;

typedef struct {
    UINT32 p_cback;
    UINT8 sec_mask;
} tBTA_HH_API_ENABLE;

typedef struct {
    UINT8 t_type, param, rpt_id;
    UINT16 data;
    UINT32 p_data;
} tBTA_HH_CMD_DATA;

typedef struct {
    UINT16 attr_mask, sub_event;
    UINT8 sub_class, app_id;
} tBTA_HH_MAINT_DEV;

typedef struct {
    UINT32 data, p_data;
} tBTA_HH_CBACK_DATA;

/* BTA_HhEnable */
void ogws_bta_hh_enable(BT_HDR *hdr, tBTA_HH_API_ENABLE *p_buf,
                        UINT8 sec_mask, UINT32 p_cback)
{
    hdr->event = BTA_HH_API_ENABLE_EVT;
    p_buf->p_cback = p_cback;
    p_buf->sec_mask = sec_mask;
}

/* bta_hh_api_enable. The unrolled E1 loop may resume partway through
 * a device. Rust publishes just the fields reached in that block. */
void ogws_bta_hh_init_device(tBTA_HH_DEV_CB *p_cb, UINT8 index,
                             UINT8 state, UINT8 invalid)
{
    p_cb->state = state;
    p_cb->hid_handle = invalid;
    p_cb->index = index;
}

/* BTA_HhAddDev. Descriptor and address copies are separate E1 calls. */
void ogws_bta_hh_add(BT_HDR *hdr, tBTA_HH_MAINT_DEV *p_buf,
                     UINT16 attr_mask, UINT8 sub_class, UINT8 app_id)
{
    hdr->event = BTA_HH_API_MAINT_DEV_EVT;
    p_buf->sub_event = BTA_HH_ADD_DEV_EVT;
    hdr->layer_specific = BTA_HH_INVALID_HANDLE;
    p_buf->attr_mask = attr_mask;
    p_buf->sub_class = sub_class;
    p_buf->app_id = app_id;
}

void ogws_bta_hh_add_device_to_list(tBTA_HH_DEV_CB *p_cb, UINT8 handle,
                                    UINT16 attr_mask, UINT8 sub_class, UINT8 app_id)
{
    p_cb->hid_handle = handle;
    p_cb->in_use = TRUE;
    p_cb->attr_mask = attr_mask;

    p_cb->sub_class = sub_class;
    p_cb->app_id    = app_id;
}

/* bta_hh_maint_dev_act and bta_hh_hdl_event. Only the sixteen real
 * handles index the native map. Synthetic addresses stay in Rust. */
void ogws_bta_hh_bind(tBTA_HH_CB *cb, UINT8 handle, UINT8 index)
{
    if (handle < BTA_HH_MAX_KNOWN)
        cb->cb_index[handle] = index;
}

UINT8 ogws_bta_hh_lookup(const tBTA_HH_CB *cb, UINT16 handle)
{
    if (handle < BTA_HH_MAX_KNOWN)
        return cb->cb_index[handle];
    return BTA_HH_MAX_KNOWN;
}

/* bta_hh_sm_execute. E1 reads the action after storing the new state. */
void ogws_bta_hh_transition(tBTA_HH_DEV_CB *p_cb, UINT8 next)
{
    p_cb->state = next;
}

/* bta_hh_open_cmpl_act. E1 retains the carry in r0. */
UINT32 ogws_bta_hh_open(tBTA_HH_CB *cb)
{
    UINT32 count = cb->cnt_num + 1;
    cb->cnt_num++;
    return count;
}

/* BTA_HhSendData and bta_hh_snd_write_dev. E1 stores the full
 * low halfword from the handle register, even on a synthetic call. */
void ogws_bta_hh_send_data(BT_HDR *hdr, tBTA_HH_CMD_DATA *p_buf,
                           UINT16 dev_handle, UINT32 p_data)
{
    hdr->event = BTA_HH_API_WRITE_DEV_EVT;
    hdr->layer_specific = dev_handle;
    p_buf->t_type = HID_TRANS_DATA;
    p_buf->data = 0;
    p_buf->param = BTA_HH_RPTT_OUTPUT;
    p_buf->p_data = p_data;
    p_buf->rpt_id = 0;
}

/* bta_hh_cback. The E1 stack slot for p_data is reloaded after
 * writing the first three fields, so Rust completes the last store. */
void ogws_bta_hh_cback(BT_HDR *hdr, tBTA_HH_CBACK_DATA *p_buf,
                       UINT16 sm_event, UINT16 dev_handle, UINT32 data)
{
    hdr->event = sm_event;
    hdr->layer_specific = dev_handle;
    p_buf->data = data;
}
