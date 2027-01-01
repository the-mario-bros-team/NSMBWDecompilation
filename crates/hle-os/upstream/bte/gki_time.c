// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/gki/common/gki_time.c (2024/03/25 REVOLUTION variant).
// Changes: eight tasks, two timers, 32-bit handles and unsigned tick math.
// Rust passes the corresponding host records. Add and remove are split at
// E1 branch boundaries so each partial update stays visible to the caller.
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

#define GKI_MAX_TASKS 8
#define GKI_UNUSED_LIST_ENTRY UINT32_C(0x80000000)

typedef struct {
    uint32_t OSTicksTilExp;
    uint32_t OSNumOrigTicks;
    uint32_t OSWaitTmr[GKI_MAX_TASKS];
    uint32_t OSTaskTmr0[GKI_MAX_TASKS];
    uint32_t OSTaskTmr0R[GKI_MAX_TASKS];
    uint32_t OSTaskTmr1[GKI_MAX_TASKS];
    uint32_t OSTaskTmr1R[GKI_MAX_TASKS];
} GKI_TIMERS;

typedef struct {
    uint32_t p_first;
    uint32_t p_last;
    uint32_t last_ticks;
} TIMER_LIST_Q;

typedef struct {
    uint32_t p_next;
    uint32_t p_prev;
    uint32_t ticks;
    uint16_t event;
    uint8_t in_use;
} TIMER_LIST_ENT;

void ogws_gki_timers_init(GKI_TIMERS *timers)
{
    uint8_t tt;

    timers->OSTicksTilExp = 0;       /* Remaining time (of OSTimeCurTimeout) before next timer expires */
    timers->OSNumOrigTicks = 0;
    for (tt = 0; tt < GKI_MAX_TASKS; tt++)
    {
        timers->OSWaitTmr   [tt] = 0;
        timers->OSTaskTmr0  [tt] = 0;
        timers->OSTaskTmr0R [tt] = 0;
        timers->OSTaskTmr1  [tt] = 0;
        timers->OSTaskTmr1R [tt] = 0;
    }
}

void ogws_gki_stop_timer1(GKI_TIMERS *timers, uint8_t task_id)
{
    if (task_id < GKI_MAX_TASKS)
    {
        timers->OSTaskTmr1R[task_id] = 0;
        timers->OSTaskTmr1 [task_id] = 0;
    }
}

void ogws_gki_init_timer_list(TIMER_LIST_Q *p_timer_listq)
{
    p_timer_listq->p_first    = 0;
    p_timer_listq->p_last     = 0;
    p_timer_listq->last_ticks = 0;

    return;
}

/* GKI_add_to_timer_list. The empty-list path has already set p_first. */
void ogws_gki_timer_append(TIMER_LIST_Q *p_timer_listq, TIMER_LIST_ENT *p_tle,
                           uint32_t handle, TIMER_LIST_ENT *tail)
{
    uint32_t nr_ticks_total;

    if (tail)
    {
        tail->p_next = handle;
        p_tle->p_prev = p_timer_listq->p_last;
    }
    p_tle->p_next = 0;
    p_timer_listq->p_last = handle;
    nr_ticks_total = p_tle->ticks;
    p_tle->ticks -= p_timer_listq->last_ticks;

    p_timer_listq->last_ticks = nr_ticks_total;
}

void ogws_gki_timer_prepend(TIMER_LIST_Q *p_timer_listq, TIMER_LIST_ENT *p_tle,
                            uint32_t handle, TIMER_LIST_ENT *head)
{
    p_tle->p_next = p_timer_listq->p_first;
    head->p_prev = handle;
    p_timer_listq->p_first = handle;
}

void ogws_gki_timer_adjust(TIMER_LIST_ENT *p_temp, const TIMER_LIST_ENT *p_tle)
{
    p_temp->ticks -= p_tle->ticks;
}

/* GKI_remove_from_timer_list. A tail removal shortens the total delay. */
void ogws_gki_timer_transfer(TIMER_LIST_ENT *next, const TIMER_LIST_ENT *p_tle)
{
    next->ticks += p_tle->ticks;
}

void ogws_gki_timer_reduce(TIMER_LIST_Q *p_timer_listq, const TIMER_LIST_ENT *p_tle)
{
    p_timer_listq->last_ticks -= p_tle->ticks;
}

void ogws_gki_timer_reset(TIMER_LIST_ENT *p_tle)
{
    p_tle->p_next = p_tle->p_prev = 0;
    p_tle->ticks = GKI_UNUSED_LIST_ENTRY;
    p_tle->in_use = 0;
}
