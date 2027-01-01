// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/stack/hid/hidh_conn.c and the corresponding
// include/revolution/BTE/stack/{hid/hid_conn.h,include/hiddefs.h}.
// Changes: split at E1 dispatch boundaries. Keep the timer, callbacks,
// RAM accesses and L2CAP calls in Rust. No guest pointers cross this ABI.
/******************************************************************************
 *
 *  Copyright (C) 2002-2012 Broadcom Corporation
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

typedef struct hid_conn
{
#define HID_CONN_STATE_UNUSED           (0)
#define HID_CONN_STATE_CONNECTING_CTRL  (1)
#define HID_CONN_STATE_CONNECTING_INTR  (2)
#define HID_CONN_STATE_CONFIG           (3)
#define HID_CONN_STATE_CONNECTED        (4)
#define HID_CONN_STATE_DISCONNECTING    (5)
#define HID_CONN_STATE_SECURITY         (6)

    UINT8             conn_state;

#define HID_CONN_FLAGS_IS_ORIG              (0x01)
#define HID_CONN_FLAGS_HIS_CTRL_CFG_DONE    (0x02)
#define HID_CONN_FLAGS_MY_CTRL_CFG_DONE     (0x04)
#define HID_CONN_FLAGS_HIS_INTR_CFG_DONE    (0x08)
#define HID_CONN_FLAGS_MY_INTR_CFG_DONE     (0x10)
#define HID_CONN_FLAGS_ALL_CONFIGURED       (0x1E)        /* All the config done */
#define HID_CONN_FLAGS_CONGESTED            (0x20)
#define HID_CONN_FLAGS_INACTIVE             (0x40)

    UINT8             conn_flags;

    UINT8             ctrl_id;
    UINT16            ctrl_cid;
    UINT16            intr_cid;
    UINT16            rem_mtu_size;
    UINT16            disc_reason;                       /* Reason for disconnecting (for HID_HDEV_EVT_CLOSE) */
} tHID_CONN;

#define HID_L2CAP_CONN_FAIL 256
#define HID_SUCCESS 0

/* hidh_l2cif_connect_ind */
void ogws_hidh_control(tHID_CONN *p_hcon, UINT16 l2cap_cid, UINT8 l2cap_id)
{
    p_hcon->conn_flags = 0;
    p_hcon->ctrl_cid   = l2cap_cid;
    p_hcon->ctrl_id    = l2cap_id;
    p_hcon->disc_reason = HID_L2CAP_CONN_FAIL;

    p_hcon->conn_state = HID_CONN_STATE_SECURITY;
}

void ogws_hidh_interrupt(tHID_CONN *p_hcon, UINT16 l2cap_cid)
{
    p_hcon->conn_state = HID_CONN_STATE_CONFIG;
    p_hcon->intr_cid   = l2cap_cid;
}

/* hidh_sec_check_complete_term. E1 reads the saved CID between stores. */
void ogws_hidh_accept(tHID_CONN *p_hcon)
{
    p_hcon->disc_reason = HID_SUCCESS;
    p_hcon->conn_state = HID_CONN_STATE_CONNECTING_INTR;
}

/* hidh_l2cif_config_ind / hidh_l2cif_config_cfm. Channel selection and
 * response delivery each precede a separate E1 basic block. */
UINT8 ogws_hidh_config(tHID_CONN *p_hcon, UINT8 completed)
{
    p_hcon->conn_flags |= completed;
    return p_hcon->conn_flags & HID_CONN_FLAGS_ALL_CONFIGURED;
}

UINT8 ogws_hidh_congested(const tHID_CONN *p_hcon)
{
    return p_hcon->conn_flags & HID_CONN_FLAGS_CONGESTED;
}

typedef struct
{
    UINT16 event;
    UINT16 len;
    UINT16 offset;
    UINT16 layer_specific;
} BT_HDR;

#define HID_GET_TRANS_FROM_HDR(x) ((x >> 4) & 0x0f)
#define HID_GET_PARAM_FROM_HDR(x) (x & 0x0f)
#define HID_PAR_REP_TYPE_MASK                       (0x03)

/* hidh_l2cif_data_ind */
UINT8 ogws_hidh_receive(BT_HDR *p_msg, UINT8 data, UINT8 *parameter, UINT8 *report)
{
    UINT8 ttype, param, rep_type;
    ttype    = HID_GET_TRANS_FROM_HDR(data);
    param    = HID_GET_PARAM_FROM_HDR(data);
    rep_type = param & HID_PAR_REP_TYPE_MASK;
    p_msg->len--;
    p_msg->offset++;
    *parameter = param;
    *report = rep_type;
    return ttype;
}

/* hidh_conn_snd_data. Preserve the full E1 register before the byte
 * store. The preceding block already masked the parameter. */
uint32_t ogws_hidh_prepend(BT_HDR *p_buf, UINT8 trans_type, uint32_t param)
{
    p_buf->offset -= 1;
    return ((uint32_t)trans_type << 4) | param;
}

void ogws_hidh_publish(BT_HDR *p_buf, uint32_t bytes_copied, uint32_t use_data)
{
    p_buf->len = (UINT16)(bytes_copied + 1 + use_data);
}
