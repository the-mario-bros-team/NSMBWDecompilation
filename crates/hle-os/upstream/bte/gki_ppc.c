// SPDX-License-Identifier: Apache-2.0
// Adapted from doldecomp/ogws e56d61f9d2ba2396af004d260735d7b736f21399
// src/revolution/BTE/rvl/gki_ppc.c (GKI_init, GKI_enable, GKI_disable)
// include/revolution/BTE/gki/platform/gki_int.h (REVOLUTION fields of tGKI_OS)
// Changes: session-owned state replaces the global. OS calls happen at their
// existing dispatch boundaries, so the mask is passed in or returned here.
// The unused padding after the masks stays in guest memory.

/******************************************************************************
 *
 *  Copyright (C) 2009-2012 Broadcom Corporation (gki_ppc.c)
 *  Copyright (C) 1999-2012 Broadcom Corporation (gki_int.h)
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

#define MAX_INT_STATE 16

typedef struct {
    uint8_t int_index;
    uint32_t int_state[MAX_INT_STATE];
} tGKI_OS;

uint32_t ogws_gki_enable(tGKI_OS *os)
{
    os->int_index--;
    return os->int_state[os->int_index];
}

void ogws_gki_disable(tGKI_OS *os, uint32_t mask)
{
    os->int_state[os->int_index] = mask;
    os->int_index++;
}

// GKI_send_event. The task check and the calls to enable and disable
// interrupts are separate E1 blocks or shared with the mask stack.
void ogws_gki_send_event(uint16_t *wait_event, uint16_t event)
{
    *wait_event |= event;
}
