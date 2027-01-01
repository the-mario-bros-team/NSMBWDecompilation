// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/stack/btm/btm_{dev,sec}.c and
// include/revolution/BTE/stack/btm/btm_int.h.
// Changes: use the Revolution field widths, split at E1 dispatches and
// intervening stores. The caller supplies owned records and keeps all
// application addresses, callbacks and buffers opaque to C.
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
#include "bt_types.h"

typedef uint8_t UINT8;
typedef uint16_t UINT16;
typedef uint32_t UINT32;

#define BTM_SEC_IN_USE        0x80
#define BTM_SEC_LINK_KEY_KNOWN 0x10
#define BTM_SEC_NAME_KNOWN    0x08
#define BTM_SEC_ENCRYPTED     0x04
#define BTM_SEC_AUTHENTICATED 0x02
#define BTM_SEC_AUTHORIZED    0x01
#define BTM_SEC_OUT_FLAGS     0x38
#define BTM_SEC_IN_FLAGS      0x07
#define BTM_CLOCK_OFFSET_VALID 0x8000

typedef struct {
    UINT32 mx_proto_id, orig_mx_chan_id, term_mx_chan_id;
    UINT16 psm;
    UINT8 security_flags, service_id;
} tBTM_SEC_SERV_REC;

typedef struct {
    UINT32 p_cur_service, p_callback, p_ref_data, timestamp;
    UINT32 trusted_mask[2];
    UINT16 hci_handle, clock_offset;
    UINT8 sec_flags, features[8], sec_state, is_originator;
    UINT8 security_required, link_key_not_sent, unk_84, unk_85;
} tBTM_SEC_DEV_REC;

/* BTM_SetSecurityLevel. Each name copy is a separate E1 call. */
void ogws_btm_set_service(tBTM_SEC_SERV_REC *p_srec, UINT16 psm,
                          UINT8 service_id, UINT32 mx_proto_id)
{
    p_srec->psm         = psm;
    p_srec->service_id  = service_id;
    p_srec->mx_proto_id = mx_proto_id;
}

void ogws_btm_set_channel(tBTM_SEC_SERV_REC *p_srec, UINT8 is_originator,
                          UINT32 mx_chan_id)
{
    if (is_originator) {
        p_srec->orig_mx_chan_id = mx_chan_id;
        p_srec->security_flags &= ~BTM_SEC_OUT_FLAGS;
    } else {
        p_srec->term_mx_chan_id = mx_chan_id;
        p_srec->security_flags &= ~BTM_SEC_IN_FLAGS;
    }
}

void ogws_btm_publish_service(tBTM_SEC_SERV_REC *p_srec, UINT8 sec_level)
{
    p_srec->security_flags |= sec_level | BTM_SEC_IN_USE;
}

/* btm_sec_alloc_dev follows the separate record clear. */
void ogws_btm_alloc_dev(tBTM_SEC_DEV_REC *p_dev_rec)
{
    p_dev_rec->sec_flags = BTM_SEC_IN_USE;
    p_dev_rec->unk_85 = 0;
}

/* btm_sec_alloc_dev and btm_sec_connected share the same sequence. */
UINT32 ogws_btm_timestamp(tBTM_SEC_DEV_REC *p_dev_rec, UINT32 dev_rec_count)
{
    p_dev_rec->timestamp = dev_rec_count++;
    return dev_rec_count;
}

/* BTM_SecAddDevice. The actual payload is copied by a later dispatch. */
void ogws_btm_add_device(tBTM_SEC_DEV_REC *p_dev_rec)
{
    p_dev_rec->sec_flags |= BTM_SEC_LINK_KEY_KNOWN;
}

/* btm_sec_l2cap_access_req and btm_sec_mx_access_request. Set the
 * service first in Rust. Its address can overlap the service flags. */
void ogws_btm_access_request(tBTM_SEC_DEV_REC *p_dev_rec, UINT8 security_required,
                             UINT8 is_originator, UINT32 p_callback,
                             UINT32 p_ref_data, UINT8 multiplexed)
{
    p_dev_rec->security_required = security_required;
    p_dev_rec->is_originator     = is_originator;
    p_dev_rec->p_callback        = p_callback;
    p_dev_rec->p_ref_data        = p_ref_data;
    if (multiplexed)
        p_dev_rec->sec_flags &= ~BTM_SEC_AUTHORIZED;
}

/* btm_sec_connected */
void ogws_btm_connected(tBTM_SEC_DEV_REC *p_dev_rec, UINT16 handle)
{
    p_dev_rec->hci_handle = handle;
    p_dev_rec->sec_flags &= ~(BTM_SEC_AUTHORIZED | BTM_SEC_AUTHENTICATED |
                              BTM_SEC_ENCRYPTED);
}

/* btm_sec_rmt_name_request_complete */
void ogws_btm_name_known(tBTM_SEC_DEV_REC *p_dev_rec)
{
    p_dev_rec->sec_flags |= BTM_SEC_NAME_KNOWN;
}

/* btm_sec_auth_complete. Called only on the success branch. */
void ogws_btm_auth_complete(tBTM_SEC_DEV_REC *p_dev_rec)
{
    p_dev_rec->sec_flags |= BTM_SEC_AUTHENTICATED;
}

/* btm_sec_update_clock_offset. The register retains its high half. */
UINT32 ogws_btm_update_clock_offset(tBTM_SEC_DEV_REC *p_dev_rec, UINT32 clock_offset)
{
    p_dev_rec->clock_offset = (UINT16)(clock_offset | BTM_CLOCK_OFFSET_VALID);
    return clock_offset | BTM_CLOCK_OFFSET_VALID;
}

/* btm_sec_execute_procedure */
void ogws_btm_procedure_complete(tBTM_SEC_DEV_REC *p_dev_rec)
{
    p_dev_rec->security_required &= ~(BTM_SEC_OUT_FLAGS | BTM_SEC_IN_FLAGS);
}
