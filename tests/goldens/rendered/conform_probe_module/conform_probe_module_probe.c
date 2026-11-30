/* conform_probe_module_probe.c: the C side of the conform_probe_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of conform_probe_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "conform_probe_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_bstr_size_0_262144_t", sizeof(logos_bstr_size_0_262144_t), alignof(logos_bstr_size_0_262144_t));
    printf("struct %s %zu %zu\n", "logos_conform_probe_Burst_event_t", sizeof(logos_conform_probe_Burst_event_t), alignof(logos_conform_probe_Burst_event_t));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Burst_event_t", "data", offsetof(logos_conform_probe_Burst_event_t, data), sizeof(((logos_conform_probe_Burst_event_t *)0)->data));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Burst_event_t", "data_len", offsetof(logos_conform_probe_Burst_event_t, data_len), sizeof(((logos_conform_probe_Burst_event_t *)0)->data_len));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Burst_event_t", "seq", offsetof(logos_conform_probe_Burst_event_t, seq), sizeof(((logos_conform_probe_Burst_event_t *)0)->seq));
    printf("typedef %s %zu %zu\n", "logos_conform_probe_Lane_kind_KIND_t", sizeof(logos_conform_probe_Lane_kind_KIND_t), alignof(logos_conform_probe_Lane_kind_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Lane_kind_CASE_Refuse", (unsigned)(LOGOS_ARM_conform_probe_Lane_kind_CASE_Refuse));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Lane_kind_CASE_Wait", (unsigned)(LOGOS_ARM_conform_probe_Lane_kind_CASE_Wait));
    printf("struct %s %zu %zu\n", "logos_conform_probe_Lane_kind_t", sizeof(logos_conform_probe_Lane_kind_t), alignof(logos_conform_probe_Lane_kind_t));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Lane_kind_t", "kind", offsetof(logos_conform_probe_Lane_kind_t, kind), sizeof(((logos_conform_probe_Lane_kind_t *)0)->kind));
    printf("typedef %s %zu %zu\n", "logos_conform_probe_Mode_KIND_t", sizeof(logos_conform_probe_Mode_KIND_t), alignof(logos_conform_probe_Mode_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Mode_CASE_Confined", (unsigned)(LOGOS_ARM_conform_probe_Mode_CASE_Confined));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Mode_CASE_Shared", (unsigned)(LOGOS_ARM_conform_probe_Mode_CASE_Shared));
    printf("struct %s %zu %zu\n", "logos_conform_probe_Mode_t", sizeof(logos_conform_probe_Mode_t), alignof(logos_conform_probe_Mode_t));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Mode_t", "kind", offsetof(logos_conform_probe_Mode_t, kind), sizeof(((logos_conform_probe_Mode_t *)0)->kind));
    printf("typedef %s %zu %zu\n", "logos_conform_probe_Panic_where_KIND_t", sizeof(logos_conform_probe_Panic_where_KIND_t), alignof(logos_conform_probe_Panic_where_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Panic_where_CASE_Async", (unsigned)(LOGOS_ARM_conform_probe_Panic_where_CASE_Async));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Panic_where_CASE_End_callback", (unsigned)(LOGOS_ARM_conform_probe_Panic_where_CASE_End_callback));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Panic_where_CASE_Handler", (unsigned)(LOGOS_ARM_conform_probe_Panic_where_CASE_Handler));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Panic_where_CASE_Lane", (unsigned)(LOGOS_ARM_conform_probe_Panic_where_CASE_Lane));
    printf("struct %s %zu %zu\n", "logos_conform_probe_Panic_where_t", sizeof(logos_conform_probe_Panic_where_t), alignof(logos_conform_probe_Panic_where_t));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Panic_where_t", "kind", offsetof(logos_conform_probe_Panic_where_t, kind), sizeof(((logos_conform_probe_Panic_where_t *)0)->kind));
    printf("typedef %s %zu %zu\n", "logos_conform_probe_Probe_kind_KIND_t", sizeof(logos_conform_probe_Probe_kind_KIND_t), alignof(logos_conform_probe_Probe_kind_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Consumer", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Consumer));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Counts", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Counts));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Fatal", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Fatal));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Gate", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Gate));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Lane", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Lane));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Panic", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Panic));
    printf("case %s %u\n", "LOGOS_ARM_conform_probe_Probe_kind_CASE_Publish", (unsigned)(LOGOS_ARM_conform_probe_Probe_kind_CASE_Publish));
    printf("struct %s %zu %zu\n", "logos_conform_probe_Probe_kind_t", sizeof(logos_conform_probe_Probe_kind_t), alignof(logos_conform_probe_Probe_kind_t));
    printf("member %s.%s %zu %zu\n", "logos_conform_probe_Probe_kind_t", "kind", offsetof(logos_conform_probe_Probe_kind_t, kind), sizeof(((logos_conform_probe_Probe_kind_t *)0)->kind));
    return 0;
}
