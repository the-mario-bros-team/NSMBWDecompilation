// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/stack/btm/btm_{acl,devctl,pm}.c and
// include/revolution/BTE/stack/{btm/btm_int.h,include/btm_api.h}.
// Changes: split at E1 dispatch, memory and callback boundaries. E1 has
// two registered requesters and one set mode. The ABI passes owned records
// with explicit mode padding and opaque callback addresses, no global BTM.
/******************************************************************************
 *
 *  Copyright (C) 2000-2012 Broadcom Corporation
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
#define HCI_DEFAULT_INACT_TOUT 32000
#define BD_FEATURES_LEN 8
#define BTM_ACL_SUPPORTED_PKTS_MASK 0xcc18
#define BTM_ACL_EXCEPTION_PKTS_MASK 0x3306
#define BTM_MAX_PM_RECORDS 2
#define MAX_L2CAP_LINKS 4
#define BTM_PM_REC_NOT_USED 0
#define BTM_PM_ST_ACTIVE 0
#define BTM_PM_ST_PENDING 4

typedef struct {
    UINT16 hci_handle, pkt_types_mask, restore_pkt_types, link_super_tout;
    UINT8 features[BD_FEATURES_LEN];
    UINT8 in_use, link_role, switch_role_state;
} tACL_CONN;

typedef struct {
    UINT16 max, min, attempt, timeout;
    UINT8 mode, padding;
} tBTM_PM_PWR_MD;

typedef struct {
    tBTM_PM_PWR_MD req_mode[BTM_MAX_PM_RECORDS], set_mode;
    UINT16 interval;
    UINT8 state, chg_ind;
} tBTM_PM_MCB;

typedef struct {
    UINT32 cback;
    UINT8 mask;
} tBTM_PM_RCB;

typedef struct {
    UINT32 p_acl_changed_cb;
    UINT16 btm_def_link_policy, btm_def_link_super_tout, btm_acl_pkt_types_supported;
    UINT8 acl_disc_reason, hci_version, local_features[BD_FEATURES_LEN];
    tBTM_PM_RCB pm_reg_db[BTM_MAX_PM_RECORDS];
    UINT8 pm_pend_link, pm_pend_id;
} tBTM_CB;

void ogws_btm_acl_init(tBTM_CB *cb)
{
    cb->btm_def_link_super_tout = HCI_DEFAULT_INACT_TOUT;
    cb->acl_disc_reason = 0xff;
}

void ogws_btm_acl_created(tACL_CONN *p, UINT16 hci_handle, UINT8 link_role)
{
    p->in_use            = TRUE;
    p->hci_handle        = hci_handle;
    p->link_role         = link_role;
    p->restore_pkt_types = 0;
}

/* btm_read_remote_features_complete and btm_read_local_features_complete */
void ogws_btm_remote_features(tACL_CONN *p_acl_cb, const UINT8 *p)
{
    for (int yy = 0; yy < BD_FEATURES_LEN; yy++)
        p_acl_cb->features[yy] = *p++;
}

void ogws_btm_local_features(tBTM_CB *cb, const UINT8 *p)
{
    for (int xx = 0; xx < BD_FEATURES_LEN; xx++)
        cb->local_features[xx] = *p++;
    cb->btm_acl_pkt_types_supported = 0x0018; /* DH1 and DM1 */
}

/* btm_set_packet_types. A version check separates the two E1 blocks.
 * The second block may also be entered with arbitrary register values. */
UINT16 ogws_btm_supported(const tBTM_CB *cb, UINT16 pkt_types)
{
    return pkt_types & BTM_ACL_SUPPORTED_PKTS_MASK & cb->btm_acl_pkt_types_supported;
}

UINT16 ogws_btm_extended(UINT16 temp_pkt_types, UINT16 pkt_types)
{
    return temp_pkt_types | (pkt_types & BTM_ACL_EXCEPTION_PKTS_MASK);
}

void ogws_btm_pm_sm_alloc(tBTM_PM_MCB *p_db)
{
    /* E1 has already returned from memset. */
    p_db->state = BTM_PM_ST_ACTIVE;
}

/* BTM_SetPowerMode. The caller has checked registration and selected
 * the request record. The source may have overlapped earlier stores. */
void ogws_btm_set_power_mode(tBTM_PM_MCB *p_cb, UINT8 pm_id, const tBTM_PM_PWR_MD *p_mode)
{
    if (pm_id < BTM_MAX_PM_RECORDS)
        p_cb->req_mode[pm_id] = *p_mode;
    p_cb->chg_ind = TRUE;
}

void ogws_btm_pm_reset(tBTM_CB *cb)
{
    cb->pm_pend_link = MAX_L2CAP_LINKS;
    for (int xx = 0; xx < BTM_MAX_PM_RECORDS; xx++)
        cb->pm_reg_db[xx].mask = BTM_PM_REC_NOT_USED;
}

/* btm_pm_snd_md_req. E1 publishes both bytes before HCI dispatch. */
void ogws_btm_pm_send(tBTM_CB *cb, UINT8 link_ind, UINT8 pm_id)
{
    cb->pm_pend_link = link_ind;
    cb->pm_pend_id = pm_id;
}

/* btm_pm_proc_cmd_status dispatches a callback between these stores. */
void ogws_btm_pm_pending(tBTM_PM_MCB *p_cb)
{
    p_cb->state = BTM_PM_ST_PENDING;
}

void ogws_btm_pm_complete(tBTM_CB *cb)
{
    cb->pm_pend_link = MAX_L2CAP_LINKS;
}

void ogws_btm_pm_proc_mode_change(tBTM_PM_MCB *p_cb, UINT8 mode, UINT16 interval)
{
    p_cb->state = mode;
    p_cb->interval = interval;
}
